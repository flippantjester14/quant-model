# v0.3 results on Nifty 50

Configurations and success rule: [PREREGISTRATION.md](PREREGISTRATION.md),
committed before either run. Each run was made once.

## Verdict

**B does not improve on A.** On `entropy_alarm` it has the same one peak with a
new alarm (2024) and more than twice the false-alarm episodes (15 against 7).
`combined_alarm` passes the letter of the success rule (same one peak, 5 false
episodes against 7), but it finds no new warning, so it does not change the
verdict.

| Rule | Peaks with a new alarm, A / B | False episodes, A / B | Chance level, A / B |
|---|---|---|---|
| entropy | 1 of 3 / 1 of 3 | 7 / 15 | 28% / 31% |
| index vol | 1 of 3 / 1 of 3 | 4 / 4 | 23% / 23% |
| stock vol | 0 of 3 / 0 of 3 | 14 / 14 | 24% / 24% |
| combined | 1 of 3 / 1 of 3 | 7 / 5 | 28% / 19% |

Things the table does not show:

- In B, entropy had a value on only 25 of the 62 days before the 2024 peak,
  because too few days were down days.
- In B, entropy alarmed on 10 February 2020, a month before the other rules,
  with the equal-weight basket 1.7% below its level of 20 January. This precedes
  a *low*, so it does not count under the success rule, and it came with 15
  false alarms elsewhere.
- Data cleaning alone changed only `stock_vol_alarm` (13 to 14 false episodes).

## Run A: v0.2 configuration

### Tool output

```
loaded 2699 rows, 44 tickers (0 rows skipped)
config: W=88 (default max(60, 2N)), L=250, Z=2
z-scores start on 2017-05-18

entropy_alarm: 218 alarm days, 10 episodes
  first episode starts: 2018-03-16, 2018-12-21, 2019-09-18, 2019-09-20, 2020-03-12, 2022-02-24, 2024-01-31, 2024-06-04, 2024-08-05, 2024-09-03

index_vol_alarm: 211 alarm days, 7 episodes
  first episode starts: 2018-04-02, 2018-10-05, 2019-09-20, 2020-03-12, 2024-06-03, 2024-08-05, 2024-08-16

stock_vol_alarm: 227 alarm days, 15 episodes
  first episode starts: 2018-05-22, 2018-07-20, 2018-08-14, 2018-08-17, 2018-09-04, 2018-09-07, 2018-09-21, 2020-03-13, 2024-03-19, 2024-04-12, 2024-05-09, 2024-05-21

combined_alarm: 218 alarm days, 10 episodes
  first episode starts: 2018-03-16, 2018-12-21, 2019-09-18, 2019-09-20, 2020-03-12, 2022-02-24, 2024-01-31, 2024-06-04, 2024-08-05, 2024-09-03

events: first alarm in the 90 calendar days before each

covid_peak (2020-01-20)
  entropy_alarm    2019-10-22 (90 days before), already on when the period began
  index_vol_alarm  2019-10-22 (90 days before), already on when the period began
  stock_vol_alarm  no alarm
  combined_alarm   2019-10-22 (90 days before), already on when the period began

covid_low (2020-03-23)
  entropy_alarm    2020-03-12 (11 days before)
  index_vol_alarm  2020-03-12 (11 days before)
  stock_vol_alarm  2020-03-13 (10 days before)
  combined_alarm   2020-03-12 (11 days before)

2022_peak (2021-10-18)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2022_low (2022-06-17)
  entropy_alarm    2022-03-21 (88 days before), already on when the period began
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   2022-03-21 (88 days before), already on when the period began

2024_peak (2024-09-27)
  entropy_alarm    2024-07-01 (88 days before), already on when the period began
  index_vol_alarm  2024-07-01 (88 days before), already on when the period began
  stock_vol_alarm  2024-07-01 (88 days before), already on when the period began
  combined_alarm   2024-07-01 (88 days before), already on when the period began

2025_low (2025-04-07)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

false-alarm episodes (starting more than 90 days from every event; 1705 such trading days)
  entropy_alarm    7
  index_vol_alarm  4
  stock_vol_alarm  14
  combined_alarm   7

wrote data/signals_A.csv
```

### scripts/event_report.py

```
entropy_alarm
  false-alarm episodes: 7   chance level: 28%
  peaks
    covid_peak  carried over from 2019-09-20 to 2019-10-25
    2022_peak   none
    2024_peak   carried over from 2024-06-04 to 2024-07-30; new 2024-08-05 to 2024-08-27; new 2024-09-03 to 2024-10-08
  lows
    covid_low   new 2020-03-12 to 2020-05-14
    2022_low    carried over from 2022-02-24 to 2022-04-01
    2025_low    none

index_vol_alarm
  false-alarm episodes: 4   chance level: 23%
  peaks
    covid_peak  carried over from 2019-09-20 to 2019-10-24
    2022_peak   none
    2024_peak   carried over from 2024-06-03 to 2024-07-24; new 2024-08-05 to 2024-08-13; new 2024-08-16 to 2024-08-19
  lows
    covid_low   new 2020-03-12 to 2020-06-17
    2022_low    none
    2025_low    none

stock_vol_alarm
  false-alarm episodes: 14   chance level: 24%
  peaks
    covid_peak  none
    2022_peak   none
    2024_peak   carried over from 2024-06-03 to 2024-07-08
  lows
    covid_low   new 2020-03-13 to 2020-06-25
    2022_low    none
    2025_low    none

combined_alarm
  false-alarm episodes: 7   chance level: 28%
  peaks
    covid_peak  carried over from 2019-09-20 to 2019-10-25
    2022_peak   none
    2024_peak   carried over from 2024-06-04 to 2024-07-30; new 2024-08-05 to 2024-08-27; new 2024-09-03 to 2024-10-08
  lows
    covid_low   new 2020-03-12 to 2020-05-14
    2022_low    carried over from 2022-02-24 to 2022-04-01
    2025_low    none
```

## Run B: `--ewma-halflife 30 --downside`

### Tool output

```
loaded 2699 rows, 44 tickers (0 rows skipped)
config: W=88 (default max(60, 2N)), L=250, Z=2
correlation: exponential weights, half-life 30 days
correlation: down days only (at least 30 per window)
z-scores start on 2017-05-18
259 of 2611 windows have too few down days: no entropy value

entropy_alarm: 194 alarm days, 21 episodes
  first episode starts: 2018-02-01, 2019-03-05, 2019-03-15, 2019-07-08, 2019-08-13, 2020-02-10, 2020-02-24, 2020-02-26, 2020-02-28, 2022-02-24, 2022-03-17, 2023-12-20

index_vol_alarm: 211 alarm days, 7 episodes
  first episode starts: 2018-04-02, 2018-10-05, 2019-09-20, 2020-03-12, 2024-06-03, 2024-08-05, 2024-08-16

stock_vol_alarm: 227 alarm days, 15 episodes
  first episode starts: 2018-05-22, 2018-07-20, 2018-08-14, 2018-08-17, 2018-09-04, 2018-09-07, 2018-09-21, 2020-03-13, 2024-03-19, 2024-04-12, 2024-05-09, 2024-05-21

combined_alarm: 121 alarm days, 8 episodes
  first episode starts: 2020-03-12, 2022-02-24, 2022-03-17, 2024-01-25, 2024-06-04, 2024-07-19, 2024-08-12, 2026-03-25

events: first alarm in the 90 calendar days before each

covid_peak (2020-01-20)
  entropy_alarm    no alarm
  index_vol_alarm  2019-10-22 (90 days before), already on when the period began
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

covid_low (2020-03-23)
  entropy_alarm    2020-02-10 (42 days before)
  index_vol_alarm  2020-03-12 (11 days before)
  stock_vol_alarm  2020-03-13 (10 days before)
  combined_alarm   2020-03-12 (11 days before)

2022_peak (2021-10-18)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2022_low (2022-06-17)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2024_peak (2024-09-27)
  entropy_alarm    2024-07-01 (88 days before), already on when the period began
  index_vol_alarm  2024-07-01 (88 days before), already on when the period began
  stock_vol_alarm  2024-07-01 (88 days before), already on when the period began
  combined_alarm   2024-07-01 (88 days before), already on when the period began

2025_low (2025-04-07)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

false-alarm episodes (starting more than 90 days from every event; 1705 such trading days)
  entropy_alarm    15
  index_vol_alarm  4
  stock_vol_alarm  14
  combined_alarm   5

wrote data/signals_B.csv
```

### scripts/event_report.py

```
entropy_alarm
  false-alarm episodes: 15   chance level: 31%
  peaks
    covid_peak  none
    2022_peak   none
    2024_peak   carried over from 2024-06-04 to 2024-07-16; new 2024-07-19 to 2024-07-22; new 2024-08-12 to 2024-08-12
  lows
    covid_low   new 2020-02-10 to 2020-02-14; new 2020-02-24 to 2020-02-24; new 2020-02-26 to 2020-02-26; new 2020-02-28 to 2020-05-05
    2022_low    none
    2025_low    none

index_vol_alarm
  false-alarm episodes: 4   chance level: 23%
  peaks
    covid_peak  carried over from 2019-09-20 to 2019-10-24
    2022_peak   none
    2024_peak   carried over from 2024-06-03 to 2024-07-24; new 2024-08-05 to 2024-08-13; new 2024-08-16 to 2024-08-19
  lows
    covid_low   new 2020-03-12 to 2020-06-17
    2022_low    none
    2025_low    none

stock_vol_alarm
  false-alarm episodes: 14   chance level: 24%
  peaks
    covid_peak  none
    2022_peak   none
    2024_peak   carried over from 2024-06-03 to 2024-07-08
  lows
    covid_low   new 2020-03-13 to 2020-06-25
    2022_low    none
    2025_low    none

combined_alarm
  false-alarm episodes: 5   chance level: 19%
  peaks
    covid_peak  none
    2022_peak   none
    2024_peak   carried over from 2024-06-04 to 2024-07-16; new 2024-07-19 to 2024-07-22; new 2024-08-12 to 2024-08-12
  lows
    covid_low   new 2020-03-12 to 2020-05-05
    2022_low    none
    2025_low    none
```

## Data cleaning log

```
downloading 50 tickers from 2016-01-01
corrected TMPV.NS: demerger of the commercial-vehicle business, not adjusted by Yahoo; NSE's special pre-open price was 400 against a previous close of 660.75
  prices before 2025-10-14 multiplied by 0.60537; that day's move -40.2% -> -1.1%
corrected TRENT.NS: 1:2 bonus (ex-date 2026-06-04) applied by Yahoo only from 2026-01-01; NSE shows +0.4% on that day
  prices before 2026-01-01 multiplied by 0.66667; that day's move -33.0% -> +0.4%
dropped BSE.NS: missing 269 of 2699 trading days (10.0%); first price 2017-02-03
dropped ETERNAL.NS: missing 1371 of 2699 trading days (50.8%); first price 2021-07-23
dropped HDFCLIFE.NS: missing 464 of 2699 trading days (17.2%); first price 2017-11-17
dropped JIOFIN.NS: missing 1886 of 2699 trading days (69.9%); first price 2023-08-21
dropped MAXHEALTH.NS: missing 1142 of 2699 trading days (42.3%); first price 2020-08-21
dropped SBILIFE.NS: missing 432 of 2699 trading days (16.0%); first price 2017-10-03
dropped 6 tickers
forward-filled 0 single-day gaps
dropped 0 rows that still had gaps
check: 6 one-day moves above 25%
  2017-10-25 SBIN.NS +27.7%
  2019-05-20 ADANIENT.NS +27.4%
  2020-03-23 AXISBANK.NS -27.9%
  2020-03-23 BAJAJFINSV.NS -25.9%
  2023-02-01 ADANIENT.NS -28.2%
  2023-02-02 ADANIENT.NS -26.7%
check: 2 days where most prices did not change
  2025-03-18, 2026-01-15
wrote data\nifty50.csv: N=44, 2016-01-01 to 2026-12-07, 2699 rows
```
