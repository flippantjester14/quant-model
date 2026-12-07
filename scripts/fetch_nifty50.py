"""Download Nifty 50 adjusted closes into data/nifty50.csv for quantum_stress.

Tickers come from nifty50_tickers.txt: today's constituents, so the history has
survivorship bias.
"""

import datetime as dt
import sys
from pathlib import Path

import pandas as pd
import yfinance as yf

ROOT = Path(__file__).resolve().parent.parent
TICKERS_FILE = ROOT / "scripts" / "nifty50_tickers.txt"
OUT = ROOT / "data" / "nifty50.csv"
START = "2016-01-01"
MAX_MISSING = 0.05
IST = dt.timezone(dt.timedelta(hours=5, minutes=30))

# Corporate actions Yahoo gets wrong, checked against NSE's daily price files:
# (ticker, first date of the break, factor for all earlier prices, reason).
CORRECTIONS = [
    (
        "TMPV.NS",
        dt.date(2025, 10, 14),
        400.0 / 660.75,
        "demerger of the commercial-vehicle business, not adjusted by Yahoo; NSE's "
        "special pre-open price was 400 against a previous close of 660.75",
    ),
    (
        "TRENT.NS",
        dt.date(2026, 1, 1),
        1 / 1.5,
        "1:2 bonus (ex-date 2026-06-04) applied by Yahoo only from 2026-01-01; "
        "NSE shows +0.4% on that day",
    ),
]


def read_tickers() -> list[str]:
    lines = TICKERS_FILE.read_text(encoding="utf-8").splitlines()
    return [t.strip() for t in lines if t.strip() and not t.startswith("#")]


def download(tickers: list[str]) -> pd.DataFrame:
    now = dt.datetime.now(IST)
    # `end` is exclusive.
    end = now.date() + dt.timedelta(days=1)
    # threads=False: parallel downloads can fail on yfinance's cache lock.
    data = yf.download(
        tickers,
        start=START,
        end=end.isoformat(),
        auto_adjust=True,
        progress=False,
        threads=False,
    )
    if data.empty:
        sys.exit("error: Yahoo returned no data")
    close = data["Close"].reindex(columns=tickers)
    # A failed download must not pass for a stock with no history.
    failed = [t for t in tickers if close[t].isna().all()]
    if failed:
        sys.exit(f"error: no data returned for {', '.join(failed)}; run again")
    close.index = pd.to_datetime(close.index).date
    close = close.sort_index()
    # Today's bar is not a close until the market has shut.
    if now.time() < dt.time(16, 0):
        close = close[close.index < now.date()]
    return close.where(close > 0)


def trading_days(close: pd.DataFrame) -> pd.DataFrame:
    """Keep dates on which at least half of the then-listed tickers traded.

    Yahoo has stray rows (holidays, special sessions) with only a few prices.
    """
    listed = close.ffill().notna().sum(axis=1)
    keep = close.notna().sum(axis=1) >= listed / 2
    sparse = close.index[~keep]
    if len(sparse):
        print(f"ignored {len(sparse)} dates where most tickers had no price:")
        print("  " + ", ".join(d.isoformat() for d in sparse))
    return close[keep]


def apply_corrections(close: pd.DataFrame) -> pd.DataFrame:
    """Rescale prices before each known break, if the break is still there."""
    close = close.copy()
    for ticker, date, factor, reason in CORRECTIONS:
        if ticker not in close:
            continue
        before = close.index < date
        previous = close.loc[before, ticker].dropna()
        if previous.empty or date not in close.index:
            print(f"correction for {ticker} skipped: {date} is not in the data")
            continue
        move = close.at[date, ticker] / previous.iloc[-1] - 1
        # Apply only to the jump described, so a fix by Yahoo is not doubled.
        if not abs((1 + move) / factor - 1) < 0.05:
            print(f"correction for {ticker} skipped: move on {date} is {move:+.1%}")
            continue
        close.loc[before, ticker] *= factor
        after = (1 + move) / factor - 1
        print(f"corrected {ticker}: {reason}")
        print(
            f"  prices before {date} multiplied by {factor:.5f}; "
            f"that day's move {move:+.1%} -> {after:+.1%}"
        )
    return close


def drop_sparse_tickers(close: pd.DataFrame) -> pd.DataFrame:
    dropped = []
    for ticker in close.columns:
        series = close[ticker]
        missing = series.isna().mean()
        if missing > MAX_MISSING:
            first = series.first_valid_index()
            history = f"first price {first}" if first else "no data returned"
            dropped.append(ticker)
            print(
                f"dropped {ticker}: missing {series.isna().sum()} of {len(series)} "
                f"trading days ({missing:.1%}); {history}"
            )
    print(f"dropped {len(dropped)} tickers")
    return close.drop(columns=dropped)


def fill_single_day_gaps(close: pd.DataFrame) -> pd.DataFrame:
    """Forward-fill gaps exactly one day long. Longer gaps are left untouched."""
    single = close.isna() & close.shift(1).notna() & close.shift(-1).notna()
    print(f"forward-filled {int(single.sum().sum())} single-day gaps")
    return close.mask(single, close.shift(1))


def report_checks(close: pd.DataFrame) -> None:
    """Print possible data problems. Nothing here changes the data."""
    change = close.pct_change(fill_method=None)
    jumps = change.stack()
    jumps = jumps[jumps.abs() > 0.25]
    print(f"check: {len(jumps)} one-day moves above 25%")
    for (date, ticker), move in jumps.items():
        print(f"  {date} {ticker} {move:+.1%}")
    flat = change.index[(change == 0).mean(axis=1) > 0.5]
    print(f"check: {len(flat)} days where most prices did not change")
    if len(flat):
        print("  " + ", ".join(d.isoformat() for d in flat))


def main() -> None:
    tickers = read_tickers()
    print(f"downloading {len(tickers)} tickers from {START}")
    close = apply_corrections(trading_days(download(tickers)))
    close = drop_sparse_tickers(close)
    if close.shape[1] < 2:
        sys.exit("error: fewer than 2 tickers left")
    close = fill_single_day_gaps(close)

    gaps = close.isna().any(axis=1)
    print(f"dropped {int(gaps.sum())} rows that still had gaps")
    close = close[~gaps]
    if close.empty:
        sys.exit("error: no complete rows left")

    report_checks(close)

    # The `.NS` suffix is left off the column names.
    close = close.rename(columns=lambda t: t.removesuffix(".NS"))
    OUT.parent.mkdir(exist_ok=True)
    close.to_csv(OUT, index_label="date", float_format="%.6f", lineterminator="\n")
    print(
        f"wrote {OUT.relative_to(ROOT)}: N={close.shape[1]}, "
        f"{close.index[0]} to {close.index[-1]}, {len(close)} rows"
    )


if __name__ == "__main__":
    main()
