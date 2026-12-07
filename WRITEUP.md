# Does correlation entropy warn of market falls?

A research note on `quantum_stress`. Not investment advice.

## 1. Question

Before a market falls, do stocks start moving together? And if so, does the von
Neumann entropy of their correlation matrix pick that up early enough to count
as a warning?

## 2. Method

**Entropy: is the crowd moving as one?** Picture a crowd in a square. On a
normal day people walk in all directions, and describing the crowd takes many
separate directions. When something frightens them, they run the same way, and
one direction describes almost everyone. For each rolling window of `W` trading
days, the tool builds the correlation matrix `C` of `N` stocks' standardized log
returns. Its eigenvalues, as shares `p_k` of their total, give

`S = −Σ p_k ln p_k / ln N`

`S` near 1 means the stocks move independently. A falling `S` means they are
locking together.

**Marchenko–Pastur: noise versus shouting.** Even unrelated stocks look
somewhat correlated over a short window, by chance. Eigenvalues of pure noise
stay below `(1 + √(N/W))²`; one above it is a real common movement shouting over
the murmur. These statistics are reported but not used for alarms.

**Baselines.**

| Baseline | What it is | Why |
|---|---|---|
| index vol | volatility of the equal-weight portfolio | also rises when correlation rises, so it is the hard baseline |
| avg stock vol | mean of each stock's own volatility | ignores correlation; pure volatility |

**Alarms.** Each series is turned into a z-score against its previous 250
values, never including the current day, so nothing looks ahead. Entropy alarms
below `−2`; the volatility series alarm above `+2`. A run of consecutive alarm
days is one episode.

**Scoring against events.** An alarm in the 90 calendar days before an event is
**new** if its episode starts inside that period and **carried over** if it began
earlier. Only a new alarm before a market *peak* counts as early warning; an
alarm before a *low* only shows the fall was noticed while under way. A
false-alarm episode starts more than 90 days from every event. The chance level
is the share of all 90-day periods that contain any alarm day.

## 3. Synthetic results: the best case

The synthetic market has 30 stocks driven by one factor. For 60 days before
the crash, correlation rises from 0.20 to 0.65 while volatility stays flat. The
crisis is built from exactly what entropy measures, so this is the method's
best case, not evidence about real markets.

To compare fairly, `calibrate` gives each rule the threshold at which it raises
2 false-alarm episodes per market on average, over 200 markets. Lead is the
first alarm day minus the crash start (negative is early).

| Rule | Threshold Z | Median lead | p10 / p90 | Alarm before crash |
|---|---|---|---|---|
| entropy | 2.78 | −27 | −42 / −12 | 99.5% |
| index vol | 2.53 | −22 | −43 / 0 | 87.0% |
| avg stock vol | 2.69 | 0 | −29 / +3 | 27.0% |
| entropy and index vol together | 2.78 | −26 | −42 / −11 | 98.5% |

Entropy was earlier than index vol in 128 markets, tied in 57 and later in 15:
a real but modest lead of about 5 days. Requiring index vol to agree added
nothing.

## 4. Nifty 50 results

**Data.** Yahoo adjusted closes for 44 of today's 50 Nifty constituents,
2016-01-01 to 2026-12-07 (six were dropped for listing too late). With 44
stocks the window is 88 days; lookback 250, threshold 2.

**Data fixes.** A screen for one-day moves beyond 25% found eight. Six match
NSE's own daily files and were kept. Two were adjustment errors:

| Ticker | Problem | Fix | Move that day |
|---|---|---|---|
| TMPV | demerger not adjusted by Yahoo | earlier prices × 400/660.75 | −40.2% → −1.1% |
| TRENT | 1:2 bonus applied from the wrong date | earlier prices ÷ 1.5 | −33.0% → +0.4% |

**Process.** v0.2 was run once on the original data. After seeing it, two
changes were chosen and written into a pre-registration, committed before any
rerun: run **A** (v0.2 settings on the cleaned data) and run **B** (exponential
weights with a 30-day half-life, and correlation from down days only). Each ran
once.

**Events.** Three peaks (20 Jan 2020, 18 Oct 2021, 27 Sep 2024) and three lows
(23 Mar 2020, 17 Jun 2022, 7 Apr 2025).

| Run and rule | Peaks with a new alarm | False-alarm episodes | Chance level |
|---|---|---|---|
| A entropy | 1 of 3 (2024) | 7 | 28% |
| A index vol | 1 of 3 (2024) | 4 | 23% |
| A avg stock vol | 0 of 3 | 14 | 24% |
| B entropy | 1 of 3 (2024) | 15 | 31% |
| B entropy and index vol | 1 of 3 (2024) | 5 | 19% |

Cleaning the data changed only avg stock vol (13 to 14 false episodes). Before
the lows, every rule alarmed 10–11 days before the COVID low; only entropy in
run A had anything before the 2022 low, and that was carried over; nothing
alarmed before the 2025 low. **B did not improve on A.**

## 5. What we learned

- **Coincident, not leading.** Entropy behaved like a stress gauge. Its COVID
  alarm came on 12 March 2020, when the basket was already 22% below its
  January level, and on the same day as index vol.
- **Shock echo.** In a flat window one violent day stays in the window for its
  full length. The last entropy episode before the 2024 peak ended on 8
  October, about when the 4 June 2024 election-result swing left the 88-day
  window. Its "warning" may only be that echo.
- **Direction-blind.** Entropy measures togetherness, not fear. The 20
  September 2019 tax-cut rally (+5.5% in a day) set off an alarm that ran into
  late October; it shows up as carried over into the COVID peak period.
- **No edge over the simple baseline.** Index vol matched entropy on peaks with
  fewer false alarms (4 against 7).
- **Small samples.** With alarms present in roughly a quarter of all 90-day
  periods, about one of three peaks would get an alarm by luck alone.
- **v0.3 was not a clean test.** Its changes were chosen after seeing v0.2 on
  the same events.

## 6. Limitations

- Survivorship bias: today's constituents were used for past years.
- Only three Nifty peaks.
- Thresholds are untuned for real data; the calibrated ones belong to the
  synthetic market.
- Yahoo data, checked only for moves beyond 25%; smaller errors would pass.
- Not investment advice.

## 7. S&P 500 sector test

Pre-registered in `PREREGISTRATION_SP500.md`, committed before the data was
fetched, and run once. Full output in `RESULTS.md`.

- **Universe:** the nine original Select Sector SPDR ETFs (XLB, XLE, XLF, XLI,
  XLK, XLP, XLU, XLV, XLY), adjusted daily closes from 2003-01-01. N = 9, so not
  directly comparable with Nifty's 44 stocks.
- **Settings, frozen:** window `max(60, 2N)` = 60, lookback 250, Z = 2.0, flat
  window. Rules: entropy, index vol, avg stock vol.
- **Events:** S&P 500 closing peaks and lows for 2008, 2011, 2018, 2020, 2022
  and 2025 (six of each).
- **Success:** entropy must (a) have a new pre-peak alarm on more peaks than
  index vol, (b) have no more false-alarm episodes than index vol, and (c) beat
  the number of peak hits its chance rate predicts, with the binomial
  probability reported.
- **One run.** Nothing changes after seeing output.

**Result: the success criterion was not met. Entropy gave no early warning
before any of the six peaks.**

| Rule | Peaks with a new alarm | Expected by chance | P(at least that many) | False-alarm episodes |
|---|---|---|---|---|
| entropy | 0 of 6 | 0.71 | 1.000 | 8 |
| index vol | 1 of 6 (2008) | 1.03 | 0.678 | 11 |
| avg stock vol | 1 of 6 (2008) | 1.23 | 0.748 | 19 |

| Condition | Entropy | Index vol | Met? |
|---|---|---|---|
| (a) more peaks with a new alarm | 0 | 1 | no |
| (b) no more false-alarm episodes | 8 | 11 | yes |
| (c) peak hits above chance | 0 | expected 0.71 | no |

Before the lows, the picture repeats Nifty's: entropy alarmed while falls were
under way (2011 low: 8 August 2011, the same day as both baselines; 2020 low: 27
February 2020, eight days after the peak and four days before the baselines;
2025 low: 4 April 2025, three weeks after the baselines). Nothing alarmed
before the 2018 peak or low. The only pre-peak alarm by any rule, index vol and
avg stock vol in August 2007, is about what chance predicts.

The S&P test supports the Nifty finding: on this evidence entropy is a
coincident stress gauge with somewhat fewer false alarms than index vol, not a
leading indicator.
