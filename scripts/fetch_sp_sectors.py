"""Download the nine original Select Sector SPDR ETFs into data/sp_sectors.csv.

Also writes data/sp_events.csv, the events fixed in PREREGISTRATION_SP500.md.
Problems are reported, never corrected.
"""

import datetime as dt
import hashlib
import sys
from pathlib import Path

import pandas as pd
import yfinance as yf

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "data" / "sp_sectors.csv"
EVENTS_OUT = ROOT / "data" / "sp_events.csv"
TICKERS = ["XLB", "XLE", "XLF", "XLI", "XLK", "XLP", "XLU", "XLV", "XLY"]
START = "2003-01-01"
MAX_MOVE = 0.15
EVENTS = """name,date
2008_peak,2007-10-09
2008_low,2009-03-09
2011_peak,2011-04-29
2011_low,2011-10-03
2018_peak,2018-09-20
2018_low,2018-12-24
2020_peak,2020-02-19
2020_low,2020-03-23
2022_peak,2022-01-03
2022_low,2022-10-12
2025_peak,2025-02-19
2025_low,2025-04-08
"""


def download() -> pd.DataFrame:
    now = dt.datetime.now(dt.timezone.utc)
    end = now.date() + dt.timedelta(days=1)  # `end` is exclusive
    data = yf.download(
        TICKERS,
        start=START,
        end=end.isoformat(),
        auto_adjust=True,
        progress=False,
        threads=False,
    )
    if data.empty:
        sys.exit("error: Yahoo returned no data")
    close = data["Close"].reindex(columns=TICKERS)
    failed = [t for t in TICKERS if close[t].isna().all()]
    if failed:
        sys.exit(f"error: no data returned for {', '.join(failed)}; run again")
    close.index = pd.to_datetime(close.index).date
    close = close.sort_index()
    # New York closes by 21:00 UTC; before 22:00 UTC today's bar may be partial.
    if now.hour < 22:
        close = close[close.index < now.date()]
    return close.where(close > 0)


def report_gaps(close: pd.DataFrame) -> pd.DataFrame:
    missing = close.isna()
    print("missing prices per ticker: " + ", ".join(f"{t} {int(n)}" for t, n in missing.sum().items()))
    bad = close.index[missing.any(axis=1)]
    print(f"dropped {len(bad)} rows with a missing price")
    if len(bad):
        print("  " + ", ".join(d.isoformat() for d in bad))
    close = close[~missing.any(axis=1)]

    dates = pd.Series(pd.to_datetime(close.index))
    gap = dates.diff().dt.days
    long = dates[gap > 4]
    print(f"check: {len(long)} gaps of more than 4 calendar days between rows")
    for i in long.index:
        print(f"  {dates[i - 1].date()} -> {dates[i].date()} ({int(gap[i])} days)")
    return close


def report_moves(close: pd.DataFrame) -> None:
    change = close.pct_change(fill_method=None).stack()
    big = change[change.abs() > MAX_MOVE]
    print(f"check: {len(big)} one-day moves beyond {MAX_MOVE:.0%} (not altered)")
    for (date, ticker), move in big.items():
        print(f"  {date} {ticker} {move:+.1%}")
    flat = (close.pct_change(fill_method=None) == 0).mean(axis=1)
    stale = flat.index[flat > 0.5]
    print(f"check: {len(stale)} days where most prices did not change")
    if len(stale):
        print("  " + ", ".join(d.isoformat() for d in stale))


def main() -> None:
    print(f"downloading {len(TICKERS)} ETFs from {START}")
    close = report_gaps(download())
    report_moves(close)
    OUT.parent.mkdir(exist_ok=True)
    close.to_csv(OUT, index_label="date", float_format="%.6f", lineterminator="\n")
    EVENTS_OUT.write_text(EVENTS, encoding="utf-8", newline="\n")
    digest = hashlib.sha256(OUT.read_bytes()).hexdigest()
    print(
        f"wrote {OUT.relative_to(ROOT)}: N={close.shape[1]}, "
        f"{close.index[0]} to {close.index[-1]}, {len(close)} rows"
    )
    print(f"sha256 {digest}")
    print(f"wrote {EVENTS_OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
