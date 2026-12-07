"""Summarize a quantum_stress signals CSV against an events CSV.

    python scripts/event_report.py data/signals.csv data/events.csv

For each rule: alarms in the 90 calendar days before each event, split into
carried over (began earlier, still on) and new (began inside the period);
false-alarm episodes (starting more than 90 days from every event); and the
chance level (share of all 90-day periods that contain an alarm day).

Events named `*_peak` and `*_low` are reported separately.
"""

import sys

import pandas as pd

HORIZON = pd.Timedelta(days=90)
RULES = ["entropy_alarm", "index_vol_alarm", "stock_vol_alarm", "combined_alarm"]


def episodes(on: pd.Series) -> list[tuple[pd.Timestamp, pd.Timestamp]]:
    run = (on != on.shift()).cumsum()
    return [(g.index[0], g.index[-1]) for _, g in on[on].groupby(run[on])]


def chance(on: pd.Series) -> float:
    ends = [d for d in on.index if d - HORIZON >= on.index[0]]
    hits = [on[(on.index >= d - HORIZON) & (on.index < d)].any() for d in ends]
    return sum(hits) / len(hits)


def main() -> None:
    signals = pd.read_csv(sys.argv[1], parse_dates=["date"], index_col="date")
    events = pd.read_csv(sys.argv[2], parse_dates=["date"])
    # Days with z-scores: the same set the Rust event report uses.
    signals = signals[signals.index_vol_z.notna()]

    for rule in RULES:
        on = signals[rule].astype(bool)
        runs = episodes(on)
        false = [
            r for r in runs if all(abs(r[0] - e) > HORIZON for e in events.date)
        ]
        print(f"\n{rule}")
        print(f"  false-alarm episodes: {len(false)}   chance level: {chance(on):.0%}")
        for kind in ("peak", "low"):
            print(f"  {kind}s")
            for name, date in events[events.name.str.endswith(kind)].itertuples(
                index=False
            ):
                start = date - HORIZON
                carried = [r for r in runs if r[0] < start <= r[1]]
                new = [r for r in runs if start <= r[0] < date]
                parts = [f"carried over from {r[0].date()} to {r[1].date()}" for r in carried]
                parts += [f"new {r[0].date()} to {r[1].date()}" for r in new]
                print(f"    {name:<11} {'; '.join(parts) or 'none'}")


if __name__ == "__main__":
    main()
