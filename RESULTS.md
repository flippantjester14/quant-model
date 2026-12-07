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

# v0.4: S&P 500 sector test

Pre-registered in [PREREGISTRATION_SP500.md](PREREGISTRATION_SP500.md),
committed before the data was fetched. Run once.

**The pre-registered success criterion was not met.** Entropy had a new alarm
before none of the six peaks; index vol had one (2008). Entropy did have fewer
false-alarm episodes (8 against 11), but it failed conditions (a) and (c).

## Tool output

```
loaded 6020 rows, 9 tickers (0 rows skipped)
config: W=60 (default max(60, 2N)), L=250, Z=2
z-scores start on 2004-03-26

entropy_alarm: 467 alarm days, 13 episodes
  first episode starts: 2005-05-17, 2006-06-15, 2008-10-15, 2010-05-10, 2011-08-08, 2011-10-10, 2015-08-24, 2018-02-05, 2020-02-27, 2020-03-02, 2022-04-22, 2025-04-04

index_vol_alarm: 609 alarm days, 24 episodes
  first episode starts: 2005-05-12, 2006-06-15, 2007-08-03, 2008-09-17, 2010-06-29, 2011-08-08, 2014-10-21, 2014-12-17, 2015-08-26, 2015-11-12, 2018-02-02, 2018-12-26

stock_vol_alarm: 673 alarm days, 27 episodes
  first episode starts: 2005-05-04, 2005-05-10, 2006-06-19, 2007-08-03, 2008-01-22, 2008-01-31, 2008-03-20, 2008-04-01, 2008-09-15, 2010-07-16, 2011-08-08, 2014-10-20

combined_alarm: 448 alarm days, 13 episodes
  first episode starts: 2005-05-17, 2006-06-15, 2008-10-15, 2010-06-07, 2011-08-08, 2011-10-10, 2015-08-24, 2018-02-05, 2020-02-27, 2020-03-02, 2022-04-22, 2025-04-04

events: first alarm in the 90 calendar days before each

2008_peak (2007-10-09)
  entropy_alarm    no alarm
  index_vol_alarm  2007-08-03 (67 days before)
  stock_vol_alarm  2007-08-03 (67 days before)
  combined_alarm   no alarm

2008_low (2009-03-09)
  entropy_alarm    2008-12-09 (90 days before), already on when the period began
  index_vol_alarm  2008-12-09 (90 days before), already on when the period began
  stock_vol_alarm  2008-12-09 (90 days before), already on when the period began
  combined_alarm   2008-12-09 (90 days before), already on when the period began

2011_peak (2011-04-29)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2011_low (2011-10-03)
  entropy_alarm    2011-08-08 (56 days before)
  index_vol_alarm  2011-08-08 (56 days before)
  stock_vol_alarm  2011-08-08 (56 days before)
  combined_alarm   2011-08-08 (56 days before)

2018_peak (2018-09-20)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2018_low (2018-12-24)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2020_peak (2020-02-19)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2020_low (2020-03-23)
  entropy_alarm    2020-02-27 (25 days before)
  index_vol_alarm  2020-03-02 (21 days before)
  stock_vol_alarm  2020-03-02 (21 days before)
  combined_alarm   2020-02-27 (25 days before)

2022_peak (2022-01-03)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2022_low (2022-10-12)
  entropy_alarm    2022-07-14 (90 days before), already on when the period began
  index_vol_alarm  2022-07-14 (90 days before), already on when the period began
  stock_vol_alarm  2022-07-14 (90 days before), already on when the period began
  combined_alarm   2022-07-14 (90 days before), already on when the period began

2025_peak (2025-02-19)
  entropy_alarm    no alarm
  index_vol_alarm  no alarm
  stock_vol_alarm  no alarm
  combined_alarm   no alarm

2025_low (2025-04-08)
  entropy_alarm    2025-04-04 (4 days before)
  index_vol_alarm  2025-03-14 (25 days before)
  stock_vol_alarm  2025-03-14 (25 days before)
  combined_alarm   2025-04-04 (4 days before)

false-alarm episodes (starting more than 90 days from every event; 4493 such trading days)
  entropy_alarm    8
  index_vol_alarm  11
  stock_vol_alarm  19
  combined_alarm   8

wrote data/sp_signals.csv
```

## scripts/event_report.py

```
entropy_alarm
  false-alarm episodes: 8   chance level: any 19%, new 12%
  peaks
    2008_peak   none
    2011_peak   none
    2018_peak   none
    2020_peak   none
    2022_peak   none
    2025_peak   none
  lows
    2008_low    carried over from 2008-10-15 to 2008-12-30
    2011_low    new 2011-08-08 to 2011-10-06
    2018_low    none
    2020_low    new 2020-02-27 to 2020-02-27; new 2020-03-02 to 2020-04-27
    2022_low    carried over from 2022-04-22 to 2022-07-25
    2025_low    new 2025-04-04 to 2025-06-27
  peaks with a new alarm: 0 of 6; expected by chance 0.71; P(at least 0 by chance) = 1.000

index_vol_alarm
  false-alarm episodes: 11   chance level: any 26%, new 17%
  peaks
    2008_peak   new 2007-08-03 to 2007-10-04
    2011_peak   none
    2018_peak   none
    2020_peak   none
    2022_peak   none
    2025_peak   none
  lows
    2008_low    carried over from 2008-09-17 to 2009-01-05
    2011_low    new 2011-08-08 to 2011-10-31
    2018_low    none
    2020_low    new 2020-03-02 to 2020-05-28
    2022_low    carried over from 2022-04-22 to 2022-07-25
    2025_low    new 2025-03-14 to 2025-03-18; new 2025-04-03 to 2025-06-16
  peaks with a new alarm: 1 of 6; expected by chance 1.03; P(at least 1 by chance) = 0.678

stock_vol_alarm
  false-alarm episodes: 19   chance level: any 30%, new 21%
  peaks
    2008_peak   new 2007-08-03 to 2007-10-16
    2011_peak   none
    2018_peak   none
    2020_peak   none
    2022_peak   none
    2025_peak   none
  lows
    2008_low    carried over from 2008-09-15 to 2009-01-02
    2011_low    new 2011-08-08 to 2011-10-31
    2018_low    none
    2020_low    new 2020-03-02 to 2020-05-29
    2022_low    carried over from 2022-03-07 to 2022-07-21
    2025_low    new 2025-03-14 to 2025-03-18; new 2025-04-03 to 2025-06-10
  peaks with a new alarm: 1 of 6; expected by chance 1.23; P(at least 1 by chance) = 0.748

pre-registered criterion for entropy_alarm
  (a) more peaks with a new alarm than index vol: NOT met (0 vs 1)
  (b) no more false-alarm episodes than index vol: met (8 vs 11)
  (c) peak hits above chance expectation: NOT met (0 vs 0.71)
  binomial P(at least 0 by chance) = 1.000 (reported, not a condition)
  overall: NOT MET
```

## Data fetch log

```
downloading 9 ETFs from 2003-01-01
missing prices per ticker: XLB 0, XLE 0, XLF 0, XLI 0, XLK 0, XLP 0, XLU 0, XLV 0, XLY 0
dropped 0 rows with a missing price
check: 2 gaps of more than 4 calendar days between rows
  2006-12-29 -> 2007-01-03 (5 days)
  2012-10-26 -> 2012-10-31 (5 days)
check: 10 one-day moves beyond 15% (not altered)
  2008-10-13 XLE +16.5%
  2008-10-28 XLE +15.2%
  2008-10-28 XLF +15.7%
  2008-11-24 XLF +15.2%
  2008-12-01 XLF -16.7%
  2009-01-20 XLF -16.5%
  2009-03-23 XLF +16.5%
  2009-04-09 XLF +15.5%
  2020-03-09 XLE -20.1%
  2020-03-24 XLE +16.0%
check: 0 days where most prices did not change
wrote data\sp_sectors.csv: N=9, 2003-01-02 to 2026-12-04, 6020 rows
sha256 d44791efcc01add66515213dad617ce7f733d25888e63bc6171048531a0964e9
wrote data\sp_events.csv
```
