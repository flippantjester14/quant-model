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
cargo run --release -- run prices.csv --window 60 --lookback 250 --z 2.0 --out signals.csv
```

`demo` writes `data/synthetic_prices.csv` and `data/synthetic_signals.csv`.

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
- You need at least `window + lookback` return days (310 by default, so 311
  price rows).
- Keep `window` larger than the number of stocks. With 50 stocks, try
  `--window 120`; otherwise the correlation matrix is rank-deficient and the
  tool warns you.

The output CSV has one row per window, dated by the window's last day:
`date, entropy, entropy_z, market_mode_share, n_signal_eigs, mp_upper,
absorption_ratio, index_vol, index_vol_z, avg_stock_vol, avg_stock_vol_z,
entropy_alarm, index_vol_alarm, stock_vol_alarm`. The z columns are empty for
the first `L` rows.

## Getting real data

The tool makes no network calls; you supply the file. For example, take daily
closes of the Nifty 50 constituents from your broker, the NSE website or another
data provider, and arrange them as one date column plus one column per ticker.

- Use prices adjusted for splits and bonuses, or an unadjusted split will look
  like a crash.
- A stock listed partway through the period causes every earlier row to be
  skipped. Drop that ticker or shorten the period.
- Using today's constituents for past years introduces survivorship bias.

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

result: entropy_alarm fired 15 days BEFORE stock_vol_alarm.

wrote data/synthetic_prices.csv and data/synthetic_signals.csv
Synthetic data only: this checks the code, and says nothing about real markets.
```

### Reading it honestly

- The direction is as designed: during herding, entropy falls and the market
  mode rises while `avg_stock_vol` stays flat on average.
- **Entropy did not beat `index_vol` here.** Both first fired on day 1019.
- `avg_stock_vol` fired on day 1034 although true volatility did not change
  until day 1060. That is sampling noise, so early alarms can happen by chance.

One seed is one draw. As a one-off check (not part of the CLI), the same setup
was run with seeds 1–200:

| rule | median first alarm vs crash start | mean false-alarm episodes |
|---|---|---|
| `entropy_alarm` | −31 days | 6.2 |
| `index_vol_alarm` | −27 days | 5.0 |
| `stock_vol_alarm` | 0 days | 5.8 |

Entropy fired before `avg_stock_vol` in 161 of 200 seeds, the same day in 15 and
later in 24. Against `index_vol` it was earlier in 134, the same day in 51 and
later in 15. So on this synthetic market entropy is usually somewhat earlier,
but it also raises more false alarms than either baseline, and seed 42 has
fewer false alarms than is typical.

## Limitations

- **Synthetic validation only.** The synthetic crisis is built from the very
  effect the detector measures. It shows the code works, not that real markets
  behave this way.
- **Thresholds are not tuned.** `W`, `L` and `Z` are plain defaults. With
  several false-alarm episodes in 690 calm days, an alarm is weak evidence.
- Rules with different false-alarm rates are not strictly comparable on lead
  time.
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
