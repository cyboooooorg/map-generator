# Opacity table

`opacity.bin` holds the absorption of the spectral lines of CO₂, water,
methane, ozone, N₂O, ethane and acetylene that the climate column integrates (`crates/science/src/radiation/spectrum.rs`,
issue #523; read by `crates/science/src/radiation/ktable.rs`), and MT_CKD's
CO₂ continuum on the same bins. The lines form a correlated-k table: within
each 20 cm⁻¹ bin from 0 to 5000 cm⁻¹
the line-by-line absorption coefficients are sorted and reduced to 8
g-points, on a grid of pressure and temperature.
`opacity-halved.bin` is the same table on 10 cm⁻¹ bins over 0-2500 cm⁻¹ at
200-300 K, read only by the test `halving_bins_keeps_the_forcing`.
`shortwave.bin` is the table of the star's near infrared that the Bond
albedo absorbs (read by `crates/science/src/radiation/shortwave.rs`;
task 7.6 of legacy issue #523): the lines of CO₂, water, methane, O₂
and ozone on the albedo's own spectral bands from 0.6 to 5 µm, with
MT_CKD's water and CO₂ continua and O₂'s collision-induced pairs (see
[Shortwave table](#shortwave-table)).

Both are built by `tools/opacity-table` (see its README) and never by the
generator, as are the text tables of the continua and the
collision-induced pairs (`mt-ckd-water.tsv`, `co2-cia.tsv`,
`pairs-cia.tsv`, see [Continua](#continua)) and of ozone (`ozone.tsv`).

## Provenance

`opacity.bin` and `opacity-halved.bin` were rebuilt on 2026-12-18 with
ethane's and acetylene's sets, broadened by air (issue #750, Wiki study
87; magic `MGOPACK4`, ten sets), by `tools/opacity-table` on the branch
`feat/titan-haze-by-height`, from the downloads of that day (below; the
other gases' lines fetched again one piece at a time, see the tool's
README). Compared code by code with the files they replace (the
eight-set tables of 2026-11-27, SHA-256 below), in both files the first
eight sets, the header but for its magic and its number of sets, and
the CO₂ continuum are equal; only the two new sets are new.

`opacity.bin` and `opacity-halved.bin` were rebuilt on 2026-11-27 with
methane's, ozone's and N₂O's sets (issue #704, study 36's second pull
request; N₂O's joined the same rebuild by the user's decision of that
day, its lines being needed for methane's overlap), by
`tools/opacity-table` on the branch `feat/climate-methane-ozone-lines`,
from the downloads of that day (below). Their first four sets were
compared code by code with the files they replace, kept as the
reference in `git show a97c1ca1:crates/science/data/opacity.bin` (and
`opacity-halved.bin`):

- `opacity-halved.bin` (0-2500 cm⁻¹): the four sets equal the old ones
  code for code, and so do the header and the CO₂ continuum.
- `opacity.bin`: the four sets equal the old ones but in the last two
  bins, 4960-5000 cm⁻¹, where 0.2 % of the codes differ (885, 1163,
  1482 and 927 of 480 000 per set): the old build had the pieces up to
  5000 cm⁻¹ only, so the wings of the lines between 5000 and 5025 cm⁻¹
  (635 of water's) were missing from it. The header and the CO₂
  continuum are equal.
- The same day's first build held seven sets (without N₂O's); the
  eight-set tables hold its seven sets code for code, in both files,
  with the same header but for the number of sets and the same CO₂
  continuum. A scratch build of the eight sets, made to measure N₂O's
  overlap before the decision, is the committed `opacity.bin` byte for
  byte.

`shortwave.bin` was rebuilt on 2026-12-05 (issue #955, study 57) on the
branch `fix/955-shortwave-o2-ch4`, from the downloads of that day
(below): from 0.6 µm instead of 0.7 µm (159 bins instead of 147), with
methane's two sets, O₂'s, ozone's and O₂'s pairs (magic `MGSWCK02`). It
was compared code by code with the file it replaces
(`git show 0637749c:crates/science/data/shortwave.bin`, magic
`MGSWCK01`, SHA-256 `de6ffe0a…` below), whose bins are its first 147
with the same edges:

- CO₂'s two sets equal the old ones code for code, and so do the CO₂
  and water continua of the 147 bins.
- Water's two sets equal them but in the old top bin, 14 172-14 364
  cm⁻¹, where 15 codes of the foreign set and 20 of the self set (of
  229 320 each) differ, all at 100 bar and in the last g-point, by up
  to 15 codes (1.1 % in `k`): the old build read water's lines up to
  14 389 cm⁻¹ only (its top plus the cutoff), so the lines just past
  it that 100 bar's pressure shift brings inside the cutoff were
  missing from it.

It was rebuilt again on 2026-12-06 on the same branch and the same
downloads with nine g-points instead of eight (see
[Shortwave table](#shortwave-table)) and compared with the eight-point
build (SHA-256 `3a3d34da…` below): the g-points of the intervals both
share (0-0.3, 0.3-0.6, 0.6-0.8, 0.8-0.9, 0.9-0.96, 0.96-0.99
and 0.998-1) equal the old ones code for code in every set,
and the continua and the pairs are byte for byte the same. A ten-point
build of the same day (SHA-256 `078043fb…`, commit `b4685bc1`) was
replaced by it.

Before 2026-11-27 the tables were copied byte for byte from the tag
`legacy-final`. The
generator is `tools/opacity-table`, at the commit `ef6ef794` of 2026-11-19
(`feat(planet): add the CO2 far wings from MT_CKD`), the last to touch
`opacity.bin` before the tag; the tables were built from HITRAN2024
(I. E. Gordon et al., 2026, doi:10.1016/j.jqsrt.2026.109807) as the server
answered on 2026-11-18 and 2026-11-19.

SHA-256 of the files:

| File | SHA-256 |
| --- | --- |
| `opacity.bin` (2026-12-18, ten sets, `MGOPACK4`) | `fd5bafc682685887a470b9ec5e1737ee42dc4663cc9a00c6faf8c3e987b34e0b` |
| `opacity-halved.bin` (2026-12-18, ten sets, `MGOPACK4`) | `cd677b99cdca72058af4b9941701a8e909994154acea9e73b3eb67dee7fea485` |
| `opacity.bin` (2026-11-27, eight sets) | `47c5515032225c2892fefc201b5d4da76df1fc9b3c5b212f2561504ca235643f` |
| `opacity-halved.bin` (2026-11-27, eight sets) | `52f1b627feccca549ab4f9114116cc58f13437b0c8f01894054cd7b57774bd66` |
| `opacity.bin` (`legacy-final`, four sets, the reference) | `d5645512b269292e752745056643c0a4faf1e4dd658cb0ddc8c141cdaaee2ae7` |
| `opacity-halved.bin` (`legacy-final`, four sets) | `497afef8d6b3fce2b45a73449a766d3958f915de476a1ee3c69ad4644efc6ab1` |
| `shortwave.bin` (2026-12-06, eight sets, nine g-points, `MGSWCK02`) | `5e9e112b509cf8f0ba06801f902fd6ed3e3f744073f8d5fbfeba0b26dfcf314a` |
| `shortwave.bin` (2026-12-05, eight sets, eight g-points, `MGSWCK02`) | `3a3d34daf94e5055536022384aa0a80b55ad560873ed271c97b9872705665757` |
| `shortwave.bin` (2026-11-19, four sets, `MGSWCK01`, the reference) | `de6ffe0a5069fc6fcbde77badace9377b40095c3352d3ba385b4aea12b1c2380` |

The line lists cannot be fetched again identically: HITRAN serves its
current data, so a new download may differ from the one the tables were
built from. Neither the tool nor `fetch.sh` checks the line lists' or
partition sums' hashes (those recorded under [Sources](#sources) are of
the downloads of that day); `fetch.sh` checks only the inputs of
the continua and the pairs (see [Continua](#continua)) and the ozone file. Rebuilding
gives a table close to these, not equal to them; keep these files as the
reference and compare their hashes before replacing them.

## Regeneration

```bash
tools/opacity-table/fetch.sh
cargo run --release -j 4 -p opacity-table
cargo run --release -j 4 -p opacity-table -- \
  --bin-width 10 --top 2500 --temperatures 200,225,250,275,300 \
  --out crates/science/data/opacity-halved.bin
cargo run --release -j 4 -p opacity-table -- --shortwave
cargo run --release -j 4 -p opacity-table -- --continua
```

The k-tables (`opacity.bin`, `opacity-halved.bin`) were not regenerated
for the port: they were `legacy-final`'s files byte for byte until
2026-11-27 (see [Provenance](#provenance)); each took ten and two
minutes on four threads then. The two
continuum files were: on 2026-11-22 the three continuum inputs were
downloaded again by hand, with the URLs of `fetch.sh`, into a scratch
`raw/` (all three matched the SHA-256 that `fetch.sh` checks), and

```bash
cargo run --release -j 4 -p opacity-table -- --continua \
  --raw <scratch>/raw --out <scratch>/out/x
cmp <scratch>/out/mt-ckd-water.tsv crates/science/data/mt-ckd-water.tsv
cmp <scratch>/out/co2-cia.tsv crates/science/data/co2-cia.tsv
```

gave both committed files byte for byte. `pairs-cia.tsv` was written on
2026-11-26 by the same command from the five pair files downloaded that
day with the URLs of `fetch.sh` (their SHA-256 equal to those of study
36's downloads of 2026-11-25, recorded below), which also gave
`mt-ckd-water.tsv` and `co2-cia.tsv` byte for byte again; its values
equal, to the last printed digit, those of the scratch binning study 36
measured with. On 2026-12-26 the same command wrote it again with the two
hydrogen files (issue #720): the 344 rows of the five older pairs, and the
two other files, came out byte for byte.

The raw downloads (about 80 MB) stay in `tools/opacity-table/raw/`, which
is git-ignored.

## Sources

| Input | Version | Where | Downloaded |
| --- | --- | --- | --- |
| H₂O lines: H₂¹⁶O, H₂¹⁸O, H₂¹⁷O, HD¹⁶O, 0-5025 cm⁻¹, 99 006 lines (shortwave: 1975-14 389 cm⁻¹, 255 613 lines, downloaded 2026-11-19) | HITRAN2024, as served (updates to May 2026) | HITRAN's public line-by-line API, `https://hitran.org/lbl/api` | 2026-11-18 |
| CO₂ lines: ¹²C¹⁶O₂, ¹³C¹⁶O₂, ¹⁶O¹²C¹⁸O, ¹⁶O¹²C¹⁷O, 0-5025 cm⁻¹, 336 165 lines (shortwave: 1975-14 389 cm⁻¹, 313 716 lines, downloaded 2026-11-19) | HITRAN2024, as served | same | 2026-11-18 |
| Partition sums of the same isotopologues | TIPS, as HITRAN serves it | `https://hitran.org/data/Q/q<id>.txt` | 2026-11-18 |
| Water continuum (in `spectrum.rs` for the longwave; binned into `shortwave.bin`) | MT_CKD 4.3 | `absco-ref_wv-mt-ckd.nc`, `https://github.com/AER-RC/MT_CKD_H2O`, tag 4.3 | 2026-11-18 |
| CO₂ continuum (in the table) | MT_CKD 4.3: LBLRTM's `contnm.f90` at commit `f66bb596`, the submodule of `AER-RC/MT_CKD` tag 4.3 | `https://github.com/AER-RC/LBLRTM` | 2026-11-19 |
| CH₄ lines: ¹²CH₄, ¹³CH₄, ¹²CH₃D, ¹³CH₃D (ids 32-35), 0-5250 cm⁻¹ in 21 pieces, 324 952 records up to 5025 cm⁻¹ (196 600, 74 815, 49 301, 4 236 by isotopologue), 324 314 lines read by the tool | HITRAN2024, as served | same API, `iso_ids_list=32,33,34,35` | 2026-11-27 |
| O₃ lines: ¹⁶O₃ and its ¹⁸O and ¹⁷O isotopologues 668, 686, 667, 676 (ids 16-20), 0-5250 cm⁻¹ in 21 pieces, 471 481 records up to 5025 cm⁻¹ (298 198, 57 907, 18 887, 65 467, 31 022), 446 231 lines read by the tool | HITRAN2024, as served | same API, `iso_ids_list=16,17,18,19,20` | 2026-11-27 |
| N₂O lines: ¹⁴N₂¹⁶O, ¹⁴N¹⁵N¹⁶O, ¹⁵N¹⁴N¹⁶O, ¹⁴N₂¹⁸O, ¹⁴N₂¹⁷O (ids 21-25), 0-5250 cm⁻¹ in 21 pieces, 440 211 records up to 5025 cm⁻¹ (228 788, 57 286, 62 405, 58 183, 33 549 by isotopologue), 433 434 lines read by the tool | HITRAN2024, as served | same API, `iso_ids_list=21,22,23,24,25` | 2026-11-27 |
| Partition sums of ids 16-25 and 32-35 | TIPS, as HITRAN serves it | `https://hitran.org/data/Q/q<id>.txt` | 2026-11-27 |
| Shortwave (`shortwave.bin` of 2026-12-05), 1975-16 897 cm⁻¹: H₂O (ids 1-4) 285 203 records (182 820, 34 511, 22 911, 44 961 by isotopologue), 285 196 lines read by the tool; CO₂ (ids 7-10) 316 987 records (132 152, 50 225, 84 881, 49 729), 314 233 read; CH₄ (ids 32-35) 338 555 records (243 154, 43 512, 51 889, none of ¹³CH₃D), 338 284 read; O₃ (ids 16-20) 216 256 records (173 475, 29 921, 9 905, 2 135, 820), 209 882 read | HITRAN2024, as served | same API, pieces of 250 cm⁻¹ from 0 to 17 000 cm⁻¹ | 2026-12-05 |
| O₂ lines: ¹⁶O₂, ¹⁶O¹⁸O, ¹⁶O¹⁷O (ids 36-38; abundances 0.995262, 3.99141e-3, 7.42235e-4 and molar masses 31.989830, 33.994076, 32.994045 g/mol of HITRAN's isotopologue table), 1750-17 000 cm⁻¹ in 61 pieces (35 empty), 3 225 records, 3 223 of them over 1975-16 897 cm⁻¹ (2 017, 678, 528), 3 223 lines read | HITRAN2024, as served | same API, `iso_ids_list=36,37,38` | 2026-12-05 |
| Partition sums of ids 36-38 | TIPS, as HITRAN serves it | `https://hitran.org/data/Q/q<id>.txt` | 2026-12-05 |
| C₂H₆ lines: ¹²C₂H₆, ¹²CH₃¹³CH₃ (ids 78, 106), 0-5250 cm⁻¹, 70 623 records (all under 5025 cm⁻¹), 70 095 lines read by the tool | HITRAN2024, as served | same API, `iso_ids_list=78,106` | 2026-12-18 |
| C₂H₂ lines: ¹²C₂H₂, H¹²C¹³CH, H¹²C¹²CD (ids 76, 77, 105), 0-5250 cm⁻¹, 72 615 records (72 362 under 5025 cm⁻¹), 72 359 lines read by the tool | HITRAN2024, as served | same API, `iso_ids_list=76,77,105` | 2026-12-18 |
| Partition sums of ids 76-78, 105, 106 | TIPS, as HITRAN serves it | `https://hitran.org/data/Q/q<id>.txt` | 2026-12-18 |

The downloads of 2026-12-18: `cat raw/lines/c2h6_*`
`a43db89b9fc4d636845a884a72e5fdabc2c0e81aaa56d4b65b15b76fef342c69`
(11 370 303 bytes), `cat raw/lines/c2h2_*`
`c0560c74444377d31e421bd4dd5aee5b3a014236e337aa86fa2d1decdfc5e58e`
(11 691 015 bytes); partition sums `q76.txt`
`4a3c3ef6ce7bf921e51c0af703042d6df0e58d1cef7c27d3d8632ebb013a477a`,
`q77.txt` `3d0e6f4fd94b4d503aa5c791ce93301154cce0c0f6ac4086f7bde31ba060df06`,
`q78.txt` `6e128ee585006db0ea4a4da8544dded9268dff2f0907923f904e1f2aaaf050f8`,
`q105.txt` `3a49c04a5733fe9e83d93ef1ad83b5e671a24cc7ac3b5dce6f669ce4e29697b1`,
`q106.txt` `865ea9a8e5f7debe97e02ec9e27d9cd84f893731770032e5866ea6004bcb0061`.

The design named HITRAN2020 (Gordon et al. 2022); HITRAN's server now
serves only its successor, HITRAN2024, so the table is built from it.

SHA-256 of the inputs of `opacity.bin`, concatenated in file-name order
(the pieces up to 5000 cm⁻¹):
`cat raw/lines/h2o_*` `55b9aaec0f3360debac33d5cd05a030d14d5c1626e0dac6347d4090132921b69`,
`cat raw/lines/co2_*` `cec95004862a0652506141e10915cddf4df065e152d6334c5691f96289360b0a`,
`absco-ref_wv-mt-ckd.nc` `69944eb8b045c268e2daeb2cddf536b99f9e9efe7e91c425067b46a5b287ddb3`,
`contnm.f90` `643f4173063d51759a0ea9e5715d0fcbd4066902452a2a5e56f62d37de69bcf7`.

The downloads of 2026-11-27 (water and CO₂ again, with methane and
ozone): `cat raw/lines/h2o_*` of the pieces up to 5000 cm⁻¹ gives the
same `55b9aaec…` as above, and of all the pieces the same `a506a99b…`;
CO₂'s pieces up to 5000 cm⁻¹ give
`4261f19c6ce9a0216bab26d4bf8925e07233ba02c60fa595c018db8f42b41610` and
all of them `90fadf9f1dfc67083eb9b89c77effb994071ef3e13c9897fd9d9c0b57bfcdfe4`
(HITRAN served CO₂ differently; the codes it gives below 4960 cm⁻¹
are the old ones, see [Provenance](#provenance)). `cat raw/lines/ch4_*`
`05dbe44e9ff434f139413b53e5b8c490ebb052f609c9788e806394bd531024c2`
(53 803 946 bytes), `cat raw/lines/o3_*`
`dd0a34fdbc5799fd98fce2a9da890602efc915358836b478c26845ae00d45c29`
(76 070 890 bytes), `cat raw/lines/n2o_*`
`2d9a2a11aa020cf0218c0867993bcaa1e543b2b32d4bc2822d13bcf86ab5da29`
(72 039 772 bytes; every record of every piece is 160 characters of
N₂O, checked). Partition sums (SHA-256):

| File | SHA-256 |
| --- | --- |
| `q16.txt` | `c30dd2fa2c621e3c907bf67d290f693fa2279d10bb1bcd36db6ec7b22d8a8bb5` |
| `q17.txt` | `9328bfa878b79a907d9e14d04bb39aa8775fe5193ffed20b275c8f017d00d910` |
| `q18.txt` | `f80e926a2ad75c963f048337991ab3f7594923cf65e17468f2b935c5c17ab42f` |
| `q19.txt` | `b1b3cf3bf0563297c172ab6ec9b0c7d2f52f0bf0ab90040fb2a55b1caefd345b` |
| `q20.txt` | `bb61492649b428b0397bbddc21cef29e72fff2757a9807357acde92176f123f6` |
| `q21.txt` | `9afea5328b9639ebd9b7876953cb14c5bef3022de0d623a14470416faf78b1c8` |
| `q22.txt` | `3267f62650f1861bbde625c1ecb56249c1785d1a08d3927d8d015205f7552287` |
| `q23.txt` | `9c75047a296eca59a5060776d96f5c44993a64744ac207e651f4db86869358df` |
| `q24.txt` | `c5a669535f0fbb967e8f3f5913acf99a639309ec0891d0252fb095b91f8ab06c` |
| `q25.txt` | `84b0d7e5ecd3c541a2fd7ad3eb07065206ffe726656062d7c98ad9aa46a9397e` |
| `q32.txt` | `114694a9c8f5faa79880bb016eff165dabe020b1d96f089d6ef585ca4fb9bc76` |
| `q33.txt` | `cfb5aefa40cf49345aa773e355eb8fcfafc6c28c968168d049daa3f52a2d50a5` |
| `q34.txt` | `541cf1e8dc6b7a14c5efea5d8eb3d0aacd2e51145f226c9d3f083352fe439ba2` |
| `q35.txt` | `2feaf85b3c25578f1cec0c891f9790f0f058d13f08c73535c98005df313dae3c` |

Three water pieces of the first
fetch that day came back mixed with another molecule's records (CO₂ in
`h2o_4000_4250.par`, CO in `h2o_5750_6000.par` and
`h2o_6000_6250.par`, some records cut short) and `h2o_13750_14000.par`
empty; they were deleted and fetched again, after which every record of
every piece is 160 characters of its own molecule.
With the pieces up to 14 500 cm⁻¹ that `shortwave.bin` reads (2026-11-19;
HITRAN answers 404 for the CO₂ pieces without lines, 13 000-13 500 and
14 250-14 500 cm⁻¹, which `fetch.sh` keeps empty), `cat raw/lines/h2o_*.par`
gives `a506a99b60f816e250c85d395cc6845a91e6fab80214cba230ee917dc965b9a3`
and `cat raw/lines/co2_*.par`
`03faa6af0b219c1d9e1b5a62202fde3825d108a1c5672defd1d3cfe4525215d9`.

The downloads of 2026-12-05 (`shortwave.bin`'s rebuild, every piece
fetched again up to 17 000 cm⁻¹; SHA-256 of the pieces concatenated in
file-name order, byte order, `.empty` markers holding nothing): water
`5cef5be7db428f442a37255c3042f10d59d008c982abbbbc24ef5a773b2ef44b`
(52 417 575 bytes, 68 pieces), CO₂
`29656c1c70aae892ccafc4a7e98e6a94a21968be26bae59ab6b1f972b481116d`
(70 721 343 bytes, 68 pieces, 6 empty: 13 000-13 500, 14 250-14 750,
15 500-15 750 and 16 750-17 000 cm⁻¹), methane
`41a08edb9655f8295bedee80f86a4d262dfed4d0f578bac0d46efb281c10f22c`
(76 237 042 bytes, 68 pieces, 15 empty), ozone
`518284707782765e429b04ce6af0c21140a28fcae5ed12b87ac4c6f167ad1195`
(78 478 806 bytes, 68 pieces, empty from 7000 cm⁻¹ up), O₂
`4a18de53cac40170ea9345ca14c5a39a5d57f76394c38145cbff7f4f59cad514`
(519 225 bytes, 61 pieces from 1750 cm⁻¹, 35 empty). The water and
CO₂ pieces up to 14 500 cm⁻¹ give
`4c98845ccf040b41a99be13ea732d0e3fff2b439572ec6b8a15981e4ba9cb498` and
`cc3a99b27cadbdf540b0febfb891bfa8c2477d267c3334d254b3d86e2cfbeb15`,
not the hashes of 2026-11-19: the bytes HITRAN serves changed, the
codes they give did not (see [Provenance](#provenance)).
`co2_1750_2000.par` first came back with 27 498 water records among
its 12 115 CO₂ ones; it was deleted and fetched again, after which
every record of every piece is 160 characters of its own molecule.
Partition sums: `q36.txt`
`cfee961a1ed969799d451c609993d8266f3362ee45210a1c2627cfc1c6018166`,
`q37.txt`
`06e902498613e3e01d3c42f4603d03a43b837b4333dd13e00fca036d5d25455c`,
`q38.txt`
`e4b62e3b8dec5095f226562721c302a18ee297fd180c3b81bfa65c7be15b4476`.

## Citations

- I. E. Gordon et al., "The HITRAN2024 molecular spectroscopic database",
  *J. Quant. Spectrosc. Radiat. Transf.* 109807 (2026),
  doi:10.1016/j.jqsrt.2026.109807.
- I. E. Gordon et al., "The HITRAN2020 molecular spectroscopic database",
  *J. Quant. Spectrosc. Radiat. Transf.* 277, 107949 (2022),
  doi:10.1016/j.jqsrt.2021.107949.
- E. J. Mlawer et al., "Development and recent evaluation of the MT_CKD
  model of continuum absorption", *Phil. Trans. R. Soc. A* 370, 2520
  (2012), doi:10.1098/rsta.2011.0295; MT_CKD_H2O 4.3, AER (2024); MT_CKD
  4.3's CO₂ continuum (mt_ckd_2.5, built on the line coupling of
  Hartmann's group) in LBLRTM's `contnm.f90`.
- S. A. Clough, F. X. Kneizys and R. W. Davies, "Line shape and the water
  vapor continuum", *Atmos. Res.* 23, 229 (1989): the line shape and
  cutoff LBLRTM and MT_CKD share.
- J. Humlíček, "Optimized computation of the Voigt and complex probability
  functions", *J. Quant. Spectrosc. Radiat. Transf.* 27, 437 (1982).
- A. A. Lacis and V. Oinas, "A description of the correlated k
  distribution method", *J. Geophys. Res.* 96, 9027 (1991).
- T. Karman et al., "Update of the HITRAN collision-induced absorption
  section", *Icarus* 328, 160 (2019), doi:10.1016/j.icarus.2019.02.034:
  the CIA files' format and definitions.
- The sources of `pairs-cia.tsv`'s blocks, as HITRAN's
  `CIA_References_2024.pdf` gives them: D. N. Chistikov et al., *J. Chem.
  Phys.* 151 (19) (2019), doi:10.1063/1.5125756 (N₂–N₂
  roto-translational); W. J. Lafferty et al., *Appl. Opt.* 35, 5911
  (1996), doi:10.1364/AO.35.005911, and Y. Baranov, W. Lafferty and
  G. Fraser, *J. Mol. Spectrosc.* 233, 160 (2005),
  doi:10.1016/j.jms.2005.06.008 (the N₂ and O₂ fundamentals);
  J.-M. Hartmann, C. Boulet and G. C. Toon, *J. Geophys. Res. Atmos.*
  122, 2419 (2017), doi:10.1002/2016JD025677 (N₂ near 2.16 µm);
  F. Thibault et al., *Appl. Opt.* 36, 563 (1997),
  doi:10.1364/ao.36.000563, and J. J. Orlando et al., *J. Geophys. Res.*
  96, 20755 (1991), doi:10.1029/91JD02042 (O₂–N₂); A. A. Finenko et al.,
  *Astrophys. J. Suppl.* 258, 33 (2022), doi:10.3847/1538-4365/ac36d3
  (N₂–CH₄); A. Borysow and L. Frommhold, *Astrophys. J.* 318, 940
  (1987), doi:10.1086/165426 (CH₄–CH₄); A. Borysow and L. Frommhold,
  *Astrophys. J.* 303, 495 (1986), doi:10.1086/164096 (N₂–H₂
  roto-translational); Wei et al., *Int. J. Hydrogen Energy* 93, 364
  (2024), doi:10.1016/j.ijhydene.2024.10.318 (H₂'s fundamental with N₂);
  A. Borysow and L. Frommhold, *Astrophys. J.* 304, 849 (1986),
  doi:10.1086/164221 (H₂–CH₄).
- The sources of O₂'s pair blocks past 5000 cm⁻¹ in `shortwave.bin`, as
  `CIA_References_2024.pdf` gives them (its reference numbers in the
  files' headers): D. Mondelain, S. Kassi and A. Campargue, *J. Geophys.
  Res. Atmos.* 124, 414 (2019), doi:10.1029/2018JD029317, and S. Kassi
  et al., *J. Geophys. Res. Atmos.* 126, e2021JD034860 (2021),
  doi:10.1029/2021JD034860 (1.27 µm, 246-346 K, [53]); E. M. Adkins et
  al., *J. Quant. Spectrosc. Radiat. Transf.* 310, 108732 (2023),
  doi:10.1016/j.jqsrt.2023.108732 (1.27 µm, 206-236 K, [58]);
  T. Karman et al., *Nature Chem.* 10, 549 (2018),
  doi:10.1038/s41557-018-0015-x (O₂–O₂ 1.06 µm, [27]); F. R. Spiering
  and W. J. van der Zande, *Phys. Chem. Chem. Phys.* 14, 9923 (2012),
  doi:10.1039/c2cp40961e (O₂–O₂ 0.92 µm, [29]); H. Tran, C. Boulet and
  J.-M. Hartmann, *J. Geophys. Res.* 111, D15210 (2006),
  doi:10.1029/2005JD006869 (A band, [4]); F. R. Spiering et al., *Phys.
  Chem. Chem. Phys.* 13, 9616 (2011), doi:10.1039/C1CP20403C (B band,
  [30]); R. Thalman and R. Volkamer, *Phys. Chem. Chem. Phys.* 15,
  15371 (2013), doi:10.1039/c3cp50968k (O₂–O₂ from 15 290 cm⁻¹, [32]).

## How the coefficients are made

- **Lines.** Each line's intensity moves from 296 K to the grid's
  temperature with HITRAN's formula (partition sum, lower-state energy,
  stimulated emission). Its Lorentz half width is
  `(296/T)^n_air γ p`, with `γ` the air-broadened width for the air
  sets and the self-broadened width (`γ_self`) for the self sets
  (HITRAN's `.par` records carry only `n_air`, used for both). Its
  centre moves by `δ_air p`. Its Doppler width is the isotopologue's.
- **Shape.** Voigt (Humlíček's W4), cut at 25 cm⁻¹ from the centre, less
  the pedestal LBLRTM removes inside the cutoff, so that MT_CKD's continua
  add exactly what the lines leave out. For water, the profile's value at
  25 cm⁻¹ (the "plinth"). For CO₂, `(2 − d²/B²)` times the Lorentz value
  at the cutoff `B` = 25 cm⁻¹, at the distance `d` from the centre (the
  `fcnt_fn` of LBLRTM's fourth function, `oprop.f90`, which MT_CKD's CO₂
  continuum assumes since mt_ckd_2.0). For methane, ozone and N₂O
  (`Pedestal::Flat`), the flat Lorentz value at the cutoff, as for
  water: `CONVF4` removes it from "all molecules other than co2"
  (`oprop.f90`, commit `f66bb596`), and none of the three has a
  continuum. The line coupling LBLRTM applies
  to CO₂'s lines is not in the `.par` records and is left out.
- **CO₂ continuum.** MT_CKD's CO₂ continuum, `C(ν)` every 2 cm⁻¹ in
  `contnm.f90` (`BLOCK DATA BFCO2`, times `XFACCO2` over 2000-2998
  cm⁻¹): the far wings of CO₂'s lines beyond the cutoff, with their
  sub-Lorentzian shape (the χ factor that Perrin & Hartmann 1989 measured
  is built into it). Each bin keeps the mean of `C` over its points, in
  cm² per molecule per cm⁻¹, and the band-head exponents of `FRNCO2`
  (2386-2434 cm⁻¹, `(T / 246 K)^n`) averaged with `C` as their weight.
  `spectrum.rs` takes the optical depth as `CONTNM` does:
  `C (p / 1013 mbar)(296 K / T) ν tanh(c₂ν / 2T)` per molecule.
- **Sampling.** Each bin is sampled uniformly at half the narrowest line
  half width in it (at most 2e6 samples per bin), the wings summed on
  coarser grids and interpolated (checked against the direct sum to
  0.5 %).
- **g-points.** The sorted coefficients of a bin are split at
  `g` = 0, 0.3, 0.6, 0.8, 0.9, 0.96, 0.99, 0.998, 1; each g-point is the
  mean coefficient of its interval, with the interval's width as its
  weight. On synthetic bands this reproduces the line-by-line mean
  transmission within 0.02 for paths from 1e-4 to 1e2 kg/m² (the builder's
  test). The shortwave table splits at nine intervals instead,
  0, 0.3, 0.6, 0.8, 0.9, 0.96, 0.99, 0.995, 0.998, 1 (see
  [Shortwave table](#shortwave-table)); each file records its own edges
  and the science crate reads them.
- **Units.** m²/kg of the gas at natural isotopic abundance (molar masses
  18.015, 44.009, 16.043, 47.997, 44.013 and 31.998 g/mol for water,
  CO₂, methane, ozone, N₂O and O₂, IUPAC 2021 standard atomic weights,
  as `science`'s `gases.rs`).

## Grid

- Pressures: 15, every half decade from 1e-5 to 100 bar (total pressure).
- Temperatures: 16, 100 to 350 K every 25 K, then 400, 500, 600, 800 and
  900 K (450 and 700 K were dropped with the fourth set, to keep the file
  under 4 MB; the eight sets made 7.7 MB, the ten make 9.6 MB).
- Sets: CO₂ broadened by air; water broadened by air; water broadened by
  itself; CO₂ broadened by itself; methane broadened by air; methane
  broadened by itself; ozone broadened by air; N₂O broadened by air
  (#704); ethane and acetylene broadened by air (#750, held only on a
  hazy air). The column mixes
  each gas's two sets by its share of the pressure, so that pure CO₂
  (Venus, Mars, a thick CO₂ air at the outer edge of the habitable zone)
  takes its self-broadened lines, some 1.3 times as wide as in air, and a
  methane-rich air (Titan's 5.65 %) its methane's own. Ozone and N₂O,
  traces in every air, have their air set only, read for both. No air
  of the model holds N₂O until it is a gas (#737); the tests give it to
  their columns.
- The science crate interpolates `ln k` linearly in `ln p` and in `T`. Past the
  grid it clamps the temperature, and scales `k` as `p` above 100 bar and
  below 1e-5 bar.

## Layout

Little-endian:

| Field | Type |
| --- | --- |
| magic `MGOPACK4` (`MGOPACK3` for the eight sets before #750, `MGOPACK2` for the four before #704; ten sets) | 8 bytes |
| bins, g-points, pressures, temperatures, sets | 5 × u32 |
| bin width, cm⁻¹ | f64 |
| g-interval edges | (g-points + 1) × f64 |
| `ln p` of the pressures, bar | pressures × f64 |
| temperatures, K | temperatures × f64 |
| `ln k` of code 1, and the step per code | 2 × f64 |
| codes | sets × pressures × temperatures × bins × g-points × u16 |
| CO₂ continuum: temperature of its band-head exponents, K (246) | f64 |
| CO₂ continuum per bin: coefficient (cm² per molecule per cm⁻¹) and exponent | bins × 2 × f64 |

A code `q` ≥ 1 stands for `ln k = −30 + (q − 1) × 48/65534` (k from
9.4e-14 to 6.6e7 m²/kg, a step of 0.07 %); code 0 is a coefficient under
9.4e-14 m²/kg, taken as nothing. `opacity.bin` is 9 604 380 bytes
(250 bins × 8 g-points × 15 pressures × 16 temperatures × 10 sets, then
the continuum's 250 bins); `opacity-halved.bin` 3 004 292 bytes. The
shortwave table has its own eight sets (magic `MGSWCK02`, below).
`crates/science/src/radiation/ktable.rs` decodes and interpolates both this
layout and the shortwave one below.

## Continua

Three text files hold the continua and the collision-induced pairs the
spectrum reads beside the tables. `tools/opacity-table -- --continua`
regenerates them from the raw downloads of `fetch.sh`, into this
directory, and writes nothing else:

- `mt-ckd-water.tsv`: MT_CKD 4.3's water continuum at every 50 cm⁻¹ from
  0 to 5000 cm⁻¹ (101 rows): the file's own points at those wavenumbers,
  not bin means (`self_absco_ref` at 296 K, `self_texp`,
  `for_absco_ref` at 296 K, from `absco-ref_wv-mt-ckd.nc`, SHA-256 above),
  printed to four significant digits.
- `co2-cia.tsv`: HITRAN's CO₂–CO₂ collision-induced absorption,
  `https://hitran.org/data/CIA/main/CO2-CO2_2024.cia` (HITRAN2024,
  documented by Terragni et al. 2025 and `CIA_Readme_2024.pdf`; SHA-256
  `9db0856cb008cb147728e3a945f818c60a02370442d492c38d7f8884c9cfadca`,
  downloaded 2026-11-22). One row per 20 cm⁻¹ cell: the trapezoid mean of
  the file's coefficient over the cell, at the 200, 300, 450 and 800 K
  columns. Each of the file's bands (roto-translational 1-750 cm⁻¹,
  dimers 1120-1850 cm⁻¹, 2510-2850, 2850-3250 and 3995-4500 cm⁻¹) takes
  the set nearest each column's temperature, held at its warmest set
  past it; a cell takes the first band it touches. Cells under
  1e-50 cm⁵/molecule² at every temperature are left out.

How the generator (`tools/opacity-table/src/cia.rs`) chooses the bands
of the CO₂ file: the file stitches measurements and calculations that
cover different bands at different temperatures, so the five regions
above are fixed in the code, with the slack of 1 cm⁻¹ on each side to
match a block to its region by its header's first and last wavenumber.
A cell takes the first region it overlaps (the regions meet at
2840-2860 cm⁻¹, where the earlier one wins). Within the region, at
each of the four temperatures, it takes the block whose temperature is
nearest, so a temperature past the block's warmest set uses that set.
The roto-translational band starts at 1 cm⁻¹ in the file, and its curve
is taken as zero at 0 cm⁻¹; elsewhere the coefficient is zero outside
the block, a cell a block only partly covers counts the rest as zero,
and a negative mean (the file's noise) counts as zero.

- `pairs-cia.tsv`: HITRAN's nitrogen, oxygen and methane pairs (study
  36, issue #703, `docs/science/longwave-absorbers.md`), downloaded on
  2026-11-25 and again on 2026-11-26 (same bytes), and its hydrogen
  pairs (issue #720), downloaded on 2026-12-26:

  | File | Where | SHA-256 | Bands below 5000 cm⁻¹ (K) | Sources of the blocks (`CIA_References_2024.pdf`) |
  | --- | --- | --- | --- | --- |
  | `N2-N2_2021.cia` | `https://hitran.org/data/CIA/main/` | `f0525f75c667802e8dbbfd7054a0a7e07863d8a4ffdb449fe80666bc658c849d` | 0-450, 0-550, 0-650 (70-400); 2000-2698 (228-272) and 1850-3000 (301-363); 4300-5000 (200-330) | Chistikov et al. 2019; Lafferty et al. 1996 and Baranov et al. 2005; Hartmann, Boulet & Toon 2017 |
  | `O2-O2_2024.cia` | same | `0146acfe5c1414b8deaa56be9a63159154479d5804d1615855888a2e1efd4961` | 1150-1950 (193-353) | Baranov et al. 2005 |
  | `O2-N2_2024.cia` | same | `90851fbfae226d7ecda93efc0de16105f72966a532adc7f1bc234cb13833799f` | 1300-1850 (193-356); 1850-3000 and 2000-2698 (228-363) | Thibault et al. 1997, Orlando et al. 1991; N₂'s band estimated from N₂–N₂ (Lafferty et al. 1996, eq. 7) |
  | `N2-CH4_2024.cia` | same | `7056ee0bc4a38a4a4d2b215b40312ba5be6029dd6098bf1b1c76d5522eb12523` | 0-800 (70-400) | Finenko et al. 2022 |
  | `CH4-CH4_2011.cia` | `https://hitran.org/data/CIA/alternate/` (the only CH₄–CH₄ file HITRAN serves) | `12de769200685d2bb7faff7550b6276ee20c9e3d3af4f318d2dc46935d39403a` | 0-990 (40-400) | Borysow & Frommhold 1987 |
  | `N2-H2_2024.cia` | `https://hitran.org/data/CIA/main/` | `986d73551da83810d4729cfaa4f49a7256eea83c6fc95ec51b4ffc1bb80badb1` | 0-1886 (40-400); 3900-5000 (296) | Borysow & Frommhold 1986 (*ApJ* 303, 495); Wei et al. 2024 |
  | `H2-CH4_eq_2011.cia` | same | `9c4c744970a50952ade2388ca78b096e293aaa82ea49a01dfc285fa619627871` | 0-1946 (40-400) | Borysow & Frommhold 1986 (*ApJ* 304, 849) |

  One row per pair and 20 cm⁻¹ cell up to 5000 cm⁻¹ (`pair
  cell_start_cm k_70K … k_400K`, cm⁵/molecule², five significant
  digits): the coefficient at every 10 K from 70 to 400 K, the grid of
  the N₂–N₂ roto-translational and N₂–CH₄ blocks. The generator
  (`cia::Cia::interpolated`) groups each file's blocks into bands (a
  block joins the first band one of whose blocks shares wavenumbers
  with it), takes each block's trapezoid mean over the cell (a negative
  point, the file's noise, counted as zero; zero outside the block),
  averages a band's blocks at the same temperature, interpolates the
  band linearly in temperature between its blocks, held at its coldest
  and warmest, and adds the bands that reach the cell. Cells under
  1e-50 cm⁵/molecule² at every temperature are left out, which leaves 127 cells
  of N₂–N₂, 41 of O₂–O₂, 86 of O₂–N₂, 40 of N₂–CH₄, 50 of CH₄–CH₄, 150 of N₂–H₂
  and 98 of H₂–CH₄, 224 439 bytes. Bands past 5000 cm⁻¹ (O₂'s visible and
  near-infrared ones) are outside the longwave spectrum and not written.
- **Terms of the CIA files:** HITRAN's pages state a citation policy
  (cite the edition, HITRAN2024, Gordon et al. 2026, and the original
  sources of the data used), no licence; the CIA readme and the files
  state none. `co2-cia.tsv` and `pairs-cia.tsv` hold derived numbers
  only (cell means), cited above and in `spectrum.rs`; the raw files are
  not committed (`tools/opacity-table/raw/` is ignored by git).

`fetch.sh` checks the SHA-256 of these inputs (the files above and
`contnm.f90`) and fails on a mismatch; it checks no line list.

## Shortwave table

`shortwave.bin` is built by `opacity-table --shortwave` from the same
kind of line lists, partition sums and line shapes as `opacity.bin`:

- **Bins:** the bands of the Bond albedo's stellar spectrum
  (`crates/science/src/radiation/starlight.rs`, ported from the legacy
  `planet::albedo::spectrum`; 240 bands even in `ln λ` from 0.2 to
  5 µm), from the one that holds 0.6 µm to 5 µm: 159 bins over
  2000-16 872 cm⁻¹, 27 to 225 cm⁻¹ wide. 0.6 µm takes in O₂'s B band
  (688 nm) and γ band (628 nm) and water's weak visible lines (issue
  #955, study 57); it was 0.7 µm (147 bins to 14 364 cm⁻¹) before
  2026-12-05. The science crate checks the table's edges against its
  bands when it loads it.
- **Grid:** the same 15 pressures; 13 temperatures, 150, 175, 200, 225,
  250, 275, 300, 325, 350, 400, 500, 650 and 900 K, so that the eight
  sets stay near 5 MB.
- **g-points:** nine, split at `g` = 0, 0.3, 0.6, 0.8, 0.9, 0.96,
  0.99, 0.995, 0.998, 1: `opacity.bin`'s eight with 0.995 added (issue
  #955, the user's decision of 2026-12-06). A numerical resolution:
  through the eight intervals, methane's 3.08-3.85 µm band (CKDMIP's
  LBLRTM spectra, Hogan & Matricardi 2020, median profile) heated the
  8-10 hPa layer 10.6 % more than line by line; through the nine,
  5.0 % (2.5 % at 89-103 hPa). Ten, with 0.98 added too, gave 2.5 %
  and 1.6 % but made Earth's heating half again as costly (150 ms
  against 100 ms) and were turned down; a converged split (400 points)
  gives −2.3 % and −2.2 %, the correlated-k method's own error. The
  table was built with eight before that day (SHA-256 `3a3d34da…`
  below).
- **Sets:** CO₂ broadened by air; water broadened by air; water
  broadened by itself; CO₂ broadened by itself; methane broadened by
  air; methane broadened by itself; O₂ broadened by air; ozone
  broadened by air. O₂'s and ozone's lines are cut with the flat
  pedestal, as methane's (`CONVF4`, see How the coefficients are made);
  O₂'s lines are its A, B and γ bands and its 1.27 and 1.06 µm bands,
  ozone's stop near 7000 cm⁻¹ in HITRAN (its 4.7, 3.3 and 2.7 µm
  bands).
- **Continua:** MT_CKD 4.3's CO₂ continuum (`contnm.f90`, to 10 000
  cm⁻¹) as in `opacity.bin`, and its water continuum, the mean over each
  bin of the file's `self_absco_ref` and `for_absco_ref` and the
  coefficient-weighted mean of `self_texp` (read from
  `absco-ref_wv-mt-ckd.nc`, NetCDF classic).
- **O₂'s pairs:** O₂–O₂ and O₂–N₂ (`O2-O2_2024.cia`, `O2-N2_2024.cia`,
  the files and SHA-256 of [Continua](#continua)), each file's mean
  coefficient over each bin at every 10 K from 70 to 400 K, the
  temperatures of `pairs-cia.tsv`, cm⁵/molecule²
  (`cia::Cia::on_bins`: each block's trapezoid mean over the bin, a
  band's blocks interpolated linearly in temperature and held at their
  ends, the bands that reach a bin added). Past 5000 cm⁻¹ the files'
  blocks are (temperatures, K; sources under [Citations](#citations)):

  | Band, cm⁻¹ | O₂–O₂ | O₂–N₂ |
  | --- | --- | --- |
  | 1.27 µm, 7545/7583-8355 (O₂–N₂ 7583/7670-8139/8355) | 206-236 (Adkins et al. 2023), 246-346 (Mondelain et al. 2019, Kassi et al. 2021), every 10 K | the same temperatures and sources |
  | 1.06 µm, 9091-9596 | 293 (Karman et al. 2018) | none |
  | 0.92 µm, 10 512-11 228 | 293 (Spiering & van der Zande 2012) | none |
  | A band, 12 600-13 840 | 296 (Tran et al. 2006) | 296 (Tran et al. 2006) |
  | B band, 14 206-14 898 | 293 (Spiering et al. 2011) | none |
  | 15 290-16 664 | 203, 233, 253, 287 (Thalman & Volkamer 2013) | none |
  | 16 645-29 837 (to the table's top) | 203, 233, 253, 273, 293 (Thalman & Volkamer 2013) | none |

  A band of a single temperature is held at every temperature. The two
  Thalman & Volkamer series abut (19 cm⁻¹ shared): they are two bands
  that add, not one (a block joins a band only when it shares more
  than half of the narrower block's wavenumbers), and their blocks
  start 16 645 to 16 791 cm⁻¹ by temperature, so the last bin's
  coefficient (16 647-16 872 cm⁻¹, at most 3.1e-48 cm⁵) is uneven in
  temperature. The O₂–O₂ blocks from 20 000 cm⁻¹ (Finkenzeller &
  Volkamer 2022) lie past the table. Below 5000 cm⁻¹ the section holds
  the same files' fundamentals (O₂–N₂'s N₂ band at 2000-3000 cm⁻¹, as
  in `pairs-cia.tsv`), so a reader that also takes `pairs-cia.tsv` there
  must take one of the two. 40 bins of O₂–O₂ and 45 of O₂–N₂ hold
  absorption. `--continua` writes `pairs-cia.tsv` byte for byte as
  before with the same binning.
- **Not in it:** CO₂–CO₂ collision-induced absorption, which the science
  crate takes from `co2-cia.tsv` (see Continua); ozone's Chappuis band,
  which its cross-sections (`ozone.tsv`) hold within 1 % (Wiki study 57
  § 4b-4c); N₂O; the nitrogen and
  methane pairs of `pairs-cia.tsv` (N₂'s fundamental at 4.3 µm and
  first overtone at 2.2 µm) and the hydrogen ones; the light past 5 µm (#988).
- **Read by the infrared too:** the longwave column's sum past
  `opacity.bin`'s 5000 cm⁻¹ (`column::beyond`, study 41, #775) takes the
  air's emission and absorption on this table's bins from 5000 cm⁻¹ to
  its top, the bin that straddles 5000 cm⁻¹ from 5000 cm⁻¹ only. Its
  grid tops out at 900 K and 100 bar as `opacity.bin`'s does, and is
  read past them the same way: a hotter level takes the 900 K lines, a
  deeper one scales them as `p`. HITRAN2024 has no hot lines (a hot
  column needs HITEMP's), so a runaway's near infrared past 900 K is
  an extrapolation (`docs/science/planet-atmospheres.md`, "Runaway
  surfaces past the published profiles").

Layout, little-endian, as `opacity.bin` but for these fields:

| Field | Type |
| --- | --- |
| magic `MGSWCK02` (`MGSWCK01` for the four sets to 0.7 µm, without the pairs) | 8 bytes |
| bins, g-points, pressures, temperatures, sets | 5 × u32 |
| bin edges, cm⁻¹, ascending | (bins + 1) × f64 |
| g-interval edges, `ln p`, temperatures, `ln k` of code 1 and step | as `opacity.bin` |
| codes, sets in the order above | sets × pressures × temperatures × bins × g-points × u16 |
| CO₂ continuum: its `T_eff` and per bin coefficient and exponent | as `opacity.bin` |
| water continuum per bin: self coefficient at 296 K, self exponent, foreign coefficient at 296 K (cm² per molecule per cm⁻¹ at 1013 mbar) | bins × 3 × f64 |
| pairs, pair temperatures (2, 34) | 2 × u32 |
| pair temperatures, K (70 to 400 every 10) | pair temperatures × f64 |
| per pair (O₂–O₂, then O₂–N₂), per bin, the mean binary absorption coefficient at each pair temperature, cm⁵/molecule² | pairs × bins × pair temperatures × f64 |

`shortwave.bin` is 4 559 492 bytes (159 bins × 9 g-points × 15
pressures × 13 temperatures × 8 sets, then the continua and the
pairs' 86 776 bytes; 4 063 404 bytes with eight g-points). The build
takes about seven minutes on four threads.

## Ozone cross-sections

`ozone.tsv` is built by `opacity-table --ozone` from one file:

- **Source:** Serdyuchenko, A., Gorshelev, V., Weber, M., Chehade, W.,
  Burrows, J. P. 2014, "High spectral resolution ozone absorption
  cross-sections – Part 2: Temperature dependence", *Atmos. Meas. Tech.*
  7, 625, doi:10.5194/amt-7-625-2014. Data file
  `serdyuchenkogorshelev5digits.dat` (IUP Bremen, molecular spectroscopy
  lab, created 05.03.2012), downloaded on 2026-11-25 from
  `https://www.iup.uni-bremen.de/gruppen/molspec/downloads/serdyuchenkogorshelev5digits.dat`:
  213.33 to 1100 nm on a 0.01 nm grid of vacuum wavelengths, cm² per
  molecule at 293 to 193 K in steps of 10 K, total relative systematic
  uncertainty under 3 % (its header).
- **SHA-256:**
  `4dfbf021b746512c192df5f0d43c54cee6ea3b4365bb490bcf6ed347f0ce7092`
  (checked by `fetch.sh`; recorded in the tool's `ozone::SHA256` and in
  the table's header, which a test of the tool compares).
- **Terms:** the data page and the file state none; the paper is
  published under CC BY 3.0. The table holds derived numbers only (the
  g-point means below), cited; the raw file is not committed
  (`tools/opacity-table/raw/` is ignored by git).
- **Reduction:** each sample goes to the band of the albedo's spectrum
  (240 bands even in `ln λ` from 0.2 to 5 µm, `starlight.rs`) that holds
  its wavelength; a band's samples at one temperature are sorted and
  averaged over the eight g-intervals of the k-tables (edges 0, 0.3,
  0.6, 0.8, 0.9, 0.96, 0.99, 0.998, 1). A negative sample (the file's
  noise around zero) counts as zero. The four bands below 213.33 nm take
  the first band's g-points; the bands past 1100 nm are not written (the
  science crate reads them as zero). All eleven temperatures of the file
  are kept, 193 to 293 K every 10 K; the science crate
  (`CrossSections::sigma`) interpolates linearly in temperature between
  them and holds the 193 K row below and the 293 K row above.
- **Layout:** comment lines (`#`), a `bands` line (count and outer
  edges, m, checked against the star's bands when the crate loads it), a
  `g` line (the g-intervals' edges), then one row per temperature and
  band, `temperature_k band sigma_1 … sigma_8`, cm² per molecule, band 0
  the bluest. 145 889 bytes (27 271 bytes at two temperatures; the 223
  and 233 K rows are byte for byte the same).
- **Checked by:** `radiation::ozone`'s tests (the Hartley peak
  1.165e-17 cm² at 255.3 nm and the Chappuis peak 5.16e-21 cm² at
  602.5 nm at 223 K, and the file's 233 K peaks, within 1e-3; the eleven
  temperatures and the interpolation) and the
  tool's (the bands and g lines, the SHA-256).

Regeneration, from the repository root:

```bash
tools/opacity-table/fetch.sh
cargo run --release -j 4 -p opacity-table -- --ozone
```

It reads `raw/serdyuchenkogorshelev5digits.dat` and writes
`crates/science/data/ozone.tsv` in under a second.
