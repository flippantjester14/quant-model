# v0.3 pre-registration

Committed before either run on the cleaned data. Nothing below changes after
seeing output.

## Runs, each exactly once

- **A:** v0.2 configuration on the cleaned Nifty data.
- **B:** `--ewma-halflife 30 --downside`, with W, L and Z at their defaults.

Events: `data/events.csv`, unchanged. Report: the tool's own output plus
`scripts/event_report.py`.

## Data cleaning

Only corporate-action errors are corrected (see `scripts/fetch_nifty50.py`).
Large moves that NSE's own files confirm are kept.

## Implementation choices not fixed by the request

- EWMA weights apply inside the W-day window; a day's age is counted in trading
  days from the window's end, including days the downside filter removes.
- A down day is one where the mean of the stocks' log returns is negative.
- Both flags change the correlation matrix only. `index_vol` and `avg_stock_vol`
  are unchanged, so their alarms must be identical in A and B.
- A window with under 30 down days has no entropy value and cannot alarm. The
  entropy z-score baseline is the previous 250 days that have a value.

## What counts as B improving on A

Judged on `entropy_alarm` and `combined_alarm`. B improves only if it has at
least as many peaks with a **new** alarm and at most as many false-alarm
episodes as A, and is strictly better on one of the two. Alarms before lows are
reported but do not count: they are not early warnings.

## Known weaknesses, stated in advance

- The v0.3 method was chosen after seeing v0.2's results on these same events,
  so this is not an out-of-sample test.
- Three peaks are too few to separate skill from luck.
- With 44 stocks and an 88-day window, downside filtering leaves roughly 40
  days, usually fewer than the number of stocks. The correlation matrix is then
  rank-deficient and entropy depends partly on how many down days there were.
