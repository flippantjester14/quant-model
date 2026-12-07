"""Summarize a quantum_stress signals CSV against an events CSV.

    python scripts/event_report.py signals.csv events.csv [--rules a,b] [--criterion]

For each rule: alarms in the 90 calendar days before each event, split into
carried over (began earlier, still on) and new (began inside the period);
false-alarm episodes (starting more than 90 days from every event); and two
chance levels over all 90-day periods [d - 90 days, d) ending on a z-scored day:

- any:  share of periods that contain an alarm day;
- new:  share of periods in which an episode starts. This is the chance rate
        for the peak test, which counts new alarms only.

For peaks, it prints the number with a new alarm, the number expected by
chance, and the binomial probability of at least that many by chance (treating
peaks as independent). Events named `*_peak` and `*_low` are reported
separately.

--criterion evaluates the S&P 500 pre-registered success criterion for
entropy_alarm against index_vol_alarm.
"""

import argparse
from math import comb

import pandas as pd

HORIZON = pd.Timedelta(days=90)
ALL_RULES = ["entropy_alarm", "index_vol_alarm", "stock_vol_alarm", "combined_alarm"]


def episodes(on: pd.Series) -> list[tuple[pd.Timestamp, pd.Timestamp]]:
    run = (on != on.shift()).cumsum()
    return [(g.index[0], g.index[-1]) for _, g in on[on].groupby(run[on])]


def period_ends(index: pd.DatetimeIndex) -> list[pd.Timestamp]:
    return [d for d in index if d - HORIZON >= index[0]]


def chance_any(on: pd.Series) -> float:
    hits = [on[(on.index >= d - HORIZON) & (on.index < d)].any() for d in period_ends(on.index)]
    return sum(hits) / len(hits)


def chance_new(on: pd.Series, runs) -> float:
    starts = pd.Series([r[0] for r in runs], dtype="datetime64[ns]")
    hits = [((starts >= d - HORIZON) & (starts < d)).any() for d in period_ends(on.index)]
    return sum(hits) / len(hits)


def binomial_tail(k: int, n: int, p: float) -> float:
    """P(X >= k) for X ~ Binomial(n, p)."""
    return sum(comb(n, j) * p**j * (1 - p) ** (n - j) for j in range(k, n + 1))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("signals")
    parser.add_argument("events")
    parser.add_argument("--rules", default=",".join(ALL_RULES))
    parser.add_argument("--criterion", action="store_true")
    args = parser.parse_args()

    signals = pd.read_csv(args.signals, parse_dates=["date"], index_col="date")
    events = pd.read_csv(args.events, parse_dates=["date"])
    # Days with z-scores: the same set the Rust event report uses.
    signals = signals[signals.index_vol_z.notna()]
    peaks = events[events.name.str.endswith("peak")]

    summary = {}
    for rule in args.rules.split(","):
        on = signals[rule].astype(bool)
        runs = episodes(on)
        false = [r for r in runs if all(abs(r[0] - e) > HORIZON for e in events.date)]
        p_new = chance_new(on, runs)
        print(f"\n{rule}")
        print(
            f"  false-alarm episodes: {len(false)}   chance level: any {chance_any(on):.0%}, "
            f"new {p_new:.0%}"
        )
        hits = 0
        for kind in ("peak", "low"):
            print(f"  {kind}s")
            for name, date in events[events.name.str.endswith(kind)].itertuples(index=False):
                start = date - HORIZON
                carried = [r for r in runs if r[0] < start <= r[1]]
                new = [r for r in runs if start <= r[0] < date]
                hits += kind == "peak" and bool(new)
                parts = [f"carried over from {r[0].date()} to {r[1].date()}" for r in carried]
                parts += [f"new {r[0].date()} to {r[1].date()}" for r in new]
                print(f"    {name:<11} {'; '.join(parts) or 'none'}")
        n = len(peaks)
        tail = binomial_tail(hits, n, p_new)
        print(
            f"  peaks with a new alarm: {hits} of {n}; expected by chance {n * p_new:.2f}; "
            f"P(at least {hits} by chance) = {tail:.3f}"
        )
        summary[rule] = (hits, len(false), n * p_new, tail)

    if args.criterion:
        e, i = summary["entropy_alarm"], summary["index_vol_alarm"]
        checks = [
            ("(a) more peaks with a new alarm than index vol", e[0] > i[0], f"{e[0]} vs {i[0]}"),
            ("(b) no more false-alarm episodes than index vol", e[1] <= i[1], f"{e[1]} vs {i[1]}"),
            ("(c) peak hits above chance expectation", e[0] > e[2], f"{e[0]} vs {e[2]:.2f}"),
        ]
        print("\npre-registered criterion for entropy_alarm")
        for label, ok, detail in checks:
            print(f"  {label}: {'met' if ok else 'NOT met'} ({detail})")
        print(f"  binomial P(at least {e[0]} by chance) = {e[3]:.3f} (reported, not a condition)")
        print(f"  overall: {'MET' if all(c[1] for c in checks) else 'NOT MET'}")


if __name__ == "__main__":
    main()
