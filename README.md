# quantum_stress

A Rust command-line tool that looks for building market stress in a basket of
stock prices, using math borrowed from quantum mechanics and random matrix
theory, and compares it with plain volatility baselines.

It is a research tool, not a trading system. Nothing here is investment advice.
"Quantum-inspired" means the formulas are borrowed; nothing quantum happens.

## The math in plain words

For each rolling window of `W` days (default 60) over `N` stocks, the tool
standardizes each stock's log returns and builds their correlation matrix `C`.

**Entropy: how much is the crowd moving as one?** Picture a crowd in a square.
On a normal day everyone walks their own way, and describing the crowd takes
many separate directions. When something frightens them, they all run the same
way, and one direction describes almost everyone. The von Neumann entropy of
`ρ = C / N` measures this. With eigenvalues `λ_k` of `C` and `p_k = λ_k / Σλ`,

`S = −Σ p_k ln p_k / ln N`

`S ≈ 1` means the stocks move independently. A falling `S` means they are
locking together.

**Random matrix theory: noise versus shouting.** In a noisy room you hear
murmurs that sound like words but are not. Even completely unrelated stocks
show some correlation over a short window, purely by chance. The
Marchenko–Pastur law says how loud that chance murmur can get: eigenvalues of
pure noise stay between `(1 − √q)²` and `(1 + √q)²`, where `q = N / W`. An
eigenvalue above the upper edge is someone shouting over the noise: a real
common movement. (The edges are exact only for very large `N` and `W`.)

| Output | Meaning |
|---|---|
| `market_mode_share` | `λ_max / Σλ`: how much of the movement is "everything together" |
| `n_signal_eigs` | eigenvalues above the noise band |
| `mp_upper` | the noise band's upper edge |
| `absorption_ratio` | share held by the top `max(1, N/5)` eigenvalues |

**Classical baselines.**

- `avg_stock_vol`: the mean of each stock's own annualized volatility. It
  ignores correlation, so it is the pure-volatility baseline.
- `index_vol`: annualized volatility of the equal-weight portfolio. It **already
  rises with correlation**, since portfolio variance is `σ²(ρ + (1−ρ)/N)`. It is
  the harder baseline to beat.

**Alarms.** Each series is compared with its own previous `L` values (default
250), never including today. The entropy alarm fires when its z-score is below
`−Z` (default 2.0); the two volatility alarms fire above `+Z`. A run of
consecutive alarm days is one episode.

A fourth rule, `combined`, requires two signals to agree: entropy z below `−Z`
**and** index volatility z above `Z/2`.

## How to run it

Needs stable Rust.

```powershell
cargo test
```

```powershell
cargo run --release -- demo
```

```powershell
cargo run --release -- synth data/my_synth.csv 30
```

```powershell
cargo run --release -- calibrate --seeds 200 --target-fa 2.0
```

```powershell
cargo run --release -- run nifty50.csv --events events.csv --out signals.csv
```

`demo` writes `data/synthetic_prices.csv` and `data/synthetic_signals.csv`.

Options of `run`:

| Option | Default | Meaning |
|---|---|---|
| `--window` | `max(60, 2·N)` | rolling window in days; the chosen value is printed |
| `--lookback` | 250 | days of history behind each z-score |
| `--z` | 2.0 | alarm threshold, shared by all rules |
| `--out` | `signals.csv` | output file |
| `--from`, `--to` | none | keep only rows in this range, both inclusive (`YYYY-MM-DD`) |
| `--events` | none | score alarms against a list of events (see below) |
| `--ewma-halflife H` | off | weight days in the window by `0.5^(age/H)` in the correlation |
| `--downside` | off | correlation from down days only (at least 30, else no value) |

`--from` removes data before the detector sees it, so the first
`window + lookback` days after it are warm-up with no alarms.

## Input format

A wide CSV with one row per trading day, oldest first:

```
date,TICKER1,TICKER2,TICKER3
2020-01-01,100.0,250.5,40.2
2020-01-02,101.2,249.0,40.9
```

- Rows with a missing, non-numeric or non-positive price are skipped, and the
  count is printed. The next return then spans the gap.
- Dates written as `YYYY-MM-DD` must be strictly increasing, or the run stops.
  Other date formats are not checked, so make sure they are oldest first.
- You need at least `window + lookback` return days (310 for 30 stocks or
  fewer, 350 for 50 stocks).
- The default window grows with the basket (`max(60, 2·N)`), so you need
  more history for more stocks. If you set `--window` at or below the number of
  stocks, the correlation matrix is rank-deficient and the tool warns you.

The output CSV has one row per window, dated by the window's last day:
`date, entropy, entropy_z, market_mode_share, n_signal_eigs, mp_upper,
absorption_ratio, index_vol, index_vol_z, avg_stock_vol, avg_stock_vol_z,
entropy_alarm, index_vol_alarm, stock_vol_alarm, combined_alarm`. The z columns are empty for
the first `L` rows.

## Getting real data

The tool makes no network calls; you supply the file. To build `nifty50.csv`:

1. Get daily closes for each Nifty 50 constituent from your broker, the NSE
   website or another data provider. Start at 2018-01-01 or earlier: with 50
   stocks the tool needs 350 trading days before the first z-score.
2. Use prices adjusted for splits and bonuses, or an unadjusted split will look
   like a crash.
3. Join them on date into one wide table: a `date` column in `YYYY-MM-DD` form,
   then one column per ticker.
4. Sort **oldest first** and save as CSV.

```
date,RELIANCE,TCS,HDFCBANK,INFY
2018-01-01,<close>,<close>,<close>,<close>
2018-01-02,<close>,<close>,<close>,<close>
```

- A stock listed partway through the period causes every earlier row to be
  skipped. Drop that ticker or shorten the period.
- Using today's constituents for past years introduces survivorship bias.

### Fetch script

`scripts/fetch_nifty50.py` does the steps above with Yahoo Finance data for the
tickers in `scripts/nifty50_tickers.txt` (NSE's list on 2026-12-07). It is a
separate Python script and does use the network; the Rust tool does not.

```powershell
python -m venv .venv
```

```powershell
.venv/Scripts/python -m pip install -r scripts/requirements.txt
```

```powershell
.venv/Scripts/python scripts/fetch_nifty50.py
```

Yahoo's adjustments are not complete: demergers and some bonus issues show up
as one-day price drops that never happened to a shareholder. The script corrects
the two such cases found so far (TMPV and TRENT) and lists every move above 25%
so you can check the rest. Smaller errors of the same kind would not be listed.

### Events file

Save as `events.csv`:

```
name,date
COVID low,2020-03-23
2022 low,2022-06-17
```

For each event, `run` prints the first alarm day of each rule in the 90
**calendar** days before it (the event day itself is not included). It then
counts, per rule, the episodes that start more than 90 days from every event.

**Read this before calling anything an early warning.** Both sample dates are
market *lows*, so the 90 days before them contain the fall itself. An alarm
there may only be reporting a crash already under way. To test warning ahead of
a fall, add rows dated at the day each fall *began*. And only the events you
list are excused: an alarm during a real sell-off you left out counts as false.

## Demo output

The synthetic market has 30 stocks: calm (days 0–999), herding where
correlation rises at flat volatility (1000–1059), a crash (1060–1149) and a
recovery.

```
config: N=30 stocks, 1500 days, W=60, L=250, Z=2.0 (seed 42)

phase              end days  entropy  market_mode  index_vol  avg_stock_vol
calm                400-999    0.863        0.232      11.2%          23.7%
end of herding    1055-1059    0.699        0.460      16.2%          24.0%
crash             1119-1149    0.356        0.776      61.3%          69.7%

alarms (crash starts on day 1060; negative = early warning; false alarms counted over days 310-999)
rule               first >= 1000  vs crash start  false-alarm episodes
entropy_alarm           day 1019        -41 days                     3
index_vol_alarm         day 1019        -41 days                     3
stock_vol_alarm         day 1034        -26 days                     3
combined_alarm          day 1019        -41 days                     3

result: entropy_alarm fired 15 days BEFORE stock_vol_alarm.

wrote data/synthetic_prices.csv and data/synthetic_signals.csv
Synthetic data only: this checks the code, and says nothing about real markets.
```

This is one seed at one shared threshold. `calibrate` is the fairer test.

## Equal-false-alarm comparison

A rule that fires more often looks earlier for free. `calibrate` gives each rule
its own threshold so that all of them average the same number of false-alarm
episodes over the calm days, then compares lead times on 200 synthetic markets
(seeds 1–200).

```
thresholds giving 2 false-alarm episodes per market
rule                  Z false eps   days  median   p10   p90  before crash  already on
entropy_alarm     2.778      2.00    8.3     -27   -42   -12         99.5%           5
index_vol_alarm   2.534      2.00    9.5     -22   -43    +0         87.0%           6
stock_vol_alarm   2.688      2.00    8.0      +0   -29    +3         27.0%           1
combined_alarm    2.776      2.00    8.3     -26   -42   -11         98.5%           5

head to head at those thresholds (markets: earlier / tie / later)
entropy_alarm    vs index_vol_alarm    128 /    57 /    15
entropy_alarm    vs stock_vol_alarm    185 /     6 /     9
combined_alarm   vs index_vol_alarm    126 /    59 /    15
combined_alarm   vs stock_vol_alarm    184 /     7 /     9
combined_alarm   vs entropy_alarm        1 /   177 /    22

tradeoff: mean false-alarm episodes | median lead
Z       entropy_alarm  index_vol_alarm  stock_vol_alarm   combined_alarm
1.5        9.72 | -37       9.05 | -34      10.24 | -16       9.58 | -36
2.0        6.17 | -31       5.04 | -27        5.76 | +0       6.13 | -31
2.5        3.10 | -28       2.19 | -23        2.83 | +0       3.08 | -28
3.0        1.35 | -25       0.70 | -16        0.91 | +1       1.35 | -25
```

What it shows, **on this synthetic market**:

- **Entropy keeps an advantage over `index_vol` at equal false-alarm rates,**
  but a modest one: a median of 5 days. It is earlier in 128 markets, tied in 57
  and later in 15. The direction was the same with `--target-fa` 1 and 4
  (median gaps of 6 and 4 days).
- It is far ahead of `avg_stock_vol`, which is expected: volatility is planted
  to stay flat until the crash. The 27% of markets where it still alarms during
  herding shows how often a rule can look early without any volatility signal.
- **The `combined` hypothesis failed.** Requiring `index_vol` to agree barely
  removes any false alarms (6.13 against 6.17 at `Z = 2`), so it is no better
  than entropy alone, and it is later in 22 markets.

## Results on real data

On Nifty 50 constituents with six dated events, no configuration showed
reliable early warning, and the v0.3 changes (`--ewma-halflife 30 --downside`)
did not improve on the plain version. See [RESULTS.md](RESULTS.md).

## Limitations

- **Synthetic success does not carry over.** The synthetic crisis is built from the very
  effect the detector measures. It shows the code works, not that real markets
  behave this way.
- **Thresholds are not tuned for real data.** `W`, `L` and `Z` are plain
  defaults. The calibrated thresholds above belong to this synthetic market and
  should not be carried over to real prices.
- `calibrate` equalizes false-alarm *episodes*, not alarm days, and counts only
  the calm phase.
- Alarms near the crash are measured from its first day, which a real market
  does not announce.
- `index_vol` uses the mean of log returns, an approximation of the equal-weight
  portfolio return.
- A stock whose price does not move for a whole window has no defined
  correlation and slightly distorts that window.
- A crisis longer than the lookback becomes the new normal for the z-score.
- **Not investment advice.**

## Next steps (Phase 2, not built)

1. **Quantum potential:** estimate the return density `p(x)` by kernel density
   estimation, set `ψ = √p`, compute `V(x) = ψ''/ψ` (with `ħ²/2m = 1`), and
   track well depth and the emergence of a double well over rolling windows.
2. **GARCH(1,1) baseline,** fitted by maximum likelihood, for next-week
   volatility forecasts.
3. **Backtest on real Nifty 50 data** around March 2020 and 2022, with
   precision and recall of alarms against realized volatility spikes.
