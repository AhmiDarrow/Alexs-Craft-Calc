# Changelog

All notable changes to **Alex's Craft Calc** are documented here.

## [Unreleased]

## [2.1.7] — 2026-12-13 — RemedyUI edition

### Fixed
- **Saved list after Update**: renaming or changing a saved recipe and pressing Update now shows
  the new name and details in the open Saved list, and tapping it loads what you just saved
  (it used to show and load the earlier version until the app restarted).
- **Oil and additive breakdown**: changing Total oils or the weight unit now updates the amounts
  and percentages in the batch results right away. Two rows of the same oil each get their line.
- **Overwrite**: when you rename a recipe to the name of another saved one and choose Overwrite,
  that other recipe is replaced and the one you were editing is kept, instead of leaving two
  recipes with the same name.
- A soap recipe saved without a name is named with today's date where you are, not the UTC date.
- A failed delete or import now shows as an error, in your language, and the Saved lists show
  whatever did get saved.

### Changed
- Deleting a saved soap or candle recipe asks first, so a stray tap on the × can't remove it.

## [2.1.6] — 2026-12-03 — RemedyUI edition

### Fixed
- Saved recipes are kept when the library cannot be read.
- Soap calculations use full-precision additive amounts.

## [2.1.5] — 2026-11-29 — RemedyUI edition

- Updated to RemedyUI 1.3.1 for faster browser rendering on the CPU and cleaner browser shutdown.

## [2.1.4] — 2026-11-25 — RemedyUI edition

### Changed
- Built on the current RemedyUI engine. Screen readers now announce the language picker as a combo box. Your recipes are unchanged.

## [2.1.3] — 2026-11-21 — RemedyUI edition

### Added
- **Android: a one-time notice when a newer official APK is out**, from the GitHub releases
  (tags `remedyui-v*`). Later quiets it for that version; Update downloads the APK (with a
  progress bar in the app) and opens the system installer so you just tap Install. Your
  recipes stay on the device. If you are offline, or you already chose Later or started
  the installer for that version, nothing is shown. Never forced, never repeated.

### Fixed
- **Android: underlined keyboard text is kept when you Save, Load, or leave a field.** Words still
  being composed (the last word with the underline, like “bar” in “Lavender bar”) were dropped on
  2.1.2. Built on RemedyUI with the input method committing composition before a field ends or
  restarts (AhmiDarrow/RemedyUI#80).
- **Android: the wiki list and search come back after leaving an article.** On 2.1.2, “← All
  articles” left an empty index (no search box, no article list). Opening the wiki fresh was fine.

## [2.1.2] — 2026-11-21 — RemedyUI edition

### Fixed
- **Android: tapping a field opens the keyboard again.** On 2.1.1, tapping a number or
  text box did nothing — no focus, no keypad — so you could not enter a recipe on a phone.
  Built on RemedyUI with the input-method view no longer covering the screen and eating
  taps (AhmiDarrow/RemedyUI#69).

## [2.1.1] — 2026-11-20 — RemedyUI edition (bugged on Android, use 2.1.2)

### Fixed
- Scrolling on Android, number pad, keyboard-aware fields, wiki Back, and long-press Share
  (see the 2.1.1 release notes). The keyboard still failed to open when tapping a field;
  that is fixed in 2.1.2.

## [2.1.0] — 2026-11-20 — RemedyUI edition

### Added (catching up with 1.1.0–1.1.1)
- **In-app languages**: English, Español, Français, Deutsch, Português (Brasil), Italiano, Русский, Polski, 日本語, 한국어, 中文（简体）, from the same catalogs as 1.1.x
  (`remedyui/data/locales`), chosen in the header or following the system; numbers are written
  and read the language's way; plurals follow each language's rules; the wiki, saved lists,
  toasts, copied, printed and shared recipe text are translated. A 1.1.x profile keeps its language.
- **About** dialog: version, source link, and Ahmi's sign-off.
- The floating **?** wiki button is back.
- **Print** opens the system's print dialog on Windows and Android (Save as PDF there too), as the browser does — no more saving a page to print.

### Changed
- Soap ⇄ Candle and a change of language keep the recipe being edited.

## [2.0.0] — 2026-11-19 — RemedyUI edition (`remedyui/`)

### Added
- **Recalculate** (soap) — one button, by the oils and on the results card, that balances the oils
  against Total oils so locked results unlock: % that total 100 set the weights, otherwise the
  weights scale to the ceiling, and with no ceiling the typed weights become Total oils
- The whole app ported to RemedyUI 1.0 (native Windows, Android, web) — see `PORT-CHECKLIST.md`

### Changed
- Shorter, plainer hint under Total oils that points at Recalculate

## [1.1.1] — 2026-11-15

### Added
- Added an About section with version info.

### Changed
- Android `versionName` / `versionCode` → **1.1.1** / `12`

## [1.1.0] — 2026-11-15

### Added
- Now available in Spanish, French, German, Portuguese (Brazil), Italian, Russian, Polish, Japanese, Korean and Chinese (Simplified). Apps use your system language by default; change it any time in Settings → Language.

### Changed
- Android `versionName` / `versionCode` → **1.1.0** / `11`

"Hope this helps" - Ahmi

## [1.0.10] — 2026-09-08

### Added
- **Additive spoon units** — enter additives in tsp/tbsp (as well as g/oz/lb); approximate per-additive densities convert to recipe weight
- Per-row **PPO / phase / % of oils** guidance under each additive
- **GitHub Actions release pipeline** — tag `v*` builds Windows (Tauri MSI) + Android debug APK and uploads them to the GitHub Release
- **CI workflow** — `npm test` + `tsc -b` on every PR and push to `main`

### Fixed
- **Mobile additives layout** — usage status and guidance were pushed off-screen (status sat in the 28px remove column)
- Results additive lines wrap instead of overflowing on narrow screens

### Changed
- Android `versionName` / `versionCode` → **1.0.10** / `10`
- Docs: README + `releases/README` describe tag → CI → assets

### Tests
- Spoon ↔ weight conversion and spoon entry through `calculateSoap`

## [1.0.9] — 2026-08-18

### Fixed
- **Relative asset URLs** — brand mark, banner, and PWA `start_url`/`scope` use `./` so Tauri/Capacitor `file://` and non-root bases load images correctly
- **Print sheets** — recipe text is fully HTML-escaped (`&`, `<`, `>`, quotes) before `document.write`
- **Save name collision** — saving without an active slot that matches an existing recipe name asks before overwrite
- **Tauri CSP** — tight default CSP instead of `null` (self + ipc + inline styles for the app shell)

### Improved
- **Recipe helpers** — `escapeHtml`, name-collision probes, and candle/soap recipe hooks extracted for smaller calculator surfaces
- **releases/README** aligned to current version; removed stray root `$null` artifact

### Tests
- Coverage for `escapeHtml` and save name-collision / overwrite behavior

## [1.0.8] — 2026-08-13

### Fixed
- **Soap calc hardening** — non-finite oil amounts, superfat, water, and fragrance no longer poison batch totals (NaN/Infinity rejected; clamps use safe fallbacks)
- **Candle calc hardening** — non-finite wax, fragrance load, vessel count, and wick diameter return a safe zero result instead of NaN
- **Percent / ceiling helpers** — `weightsMatchCeiling` and `isPercentTotalLocked` reject non-finite inputs so NaN cannot unlock results
- **Soap UI** — changing units converts additive weights; presets and Custom clear leftover additives

### Tests
- Adversarial coverage: empty/zero/negative oils, NaN/∞ oils and clamps, unknown oil ids, candle NaN paths, wick NaN diameter, import garbage / null amounts / prototype-pollution keys

## [1.0.7] — 2026-08-10

### Added
- **21 new oils/butters** in the soap catalog with SAP values and wiki blurbs
- Mobile polish pass across calculator chrome and oil entry

### Fixed
- Fatty-acid quality profile audit fixes
- Additives support polish (catalog, usage status, recipe I/O)

## [1.0.6] — 2026-08-10

### Added
- **Soap quality profile** — live fatty-acid breakdown (palmitic, stearic, oleic, linoleic, linolenic, ricinoleic, lauric/myristic) with per-acid good ranges and low/OK/high status, so you can see where a recipe sits and adjust toward a target bar
- **Additives & add-ins support** — new card between oils and lye/water for ground oats, clays, honey, milks, salts, botanicals, silk, chelators, colorants, antioxidants (18-item catalog)
  - Each additive shows recommended % of oils, spoon measure (PPO), phase to add, benefits, cautions, and live OK/low/high usage status
  - Results table + batch stat; additives saved/loaded/shared with recipes; out-of-range usage warnings
  - **Citric acid lye compensation** — adding citric acid automatically adds the extra NaOH/KOH it consumes (+0.624 g NaOH / +0.88 g KOH per gram)
- **Wiki expansion** — new articles: soap additives & add-ins guide, fatty-acid quality guide, lye calculation corrections, plus per-product reference depth

### Fixed
- **Lye calculations** — NaOH purity corrected to 100% and KOH to 90% (industrial grades); per-oil SAP values now take priority over the generic average; water-as-% is computed off total oil weight (soapcalc parity); NaOH↔KOH conversion now uses the molecular-weight ratio (1.403) instead of a flat factor
- **Quality ranges** aligned to soapcalc.net published bands (hardness, cleansing, conditioning, creaminess, longevity, iodine) with null-safe statuses

### Tests
- New coverage: lye purity, NaOH↔KOH conversion, water %-of-oils, fatty-acid profile math, additive usage status/warnings, citric-acid lye compensation (NaOH + KOH), storage round-trip with additives

## [1.0.5] — 2026-08-09

### Changed
- **Unified recipe I/O** — toolbar is now **Save / Saved / Load / Share** (plus Copy · Print)
- Removed separate **Import · Export · Export all** buttons; same portable JSON still works via Load / Share
- **Load** picks a recipe file or library backup and merges into Saved (opens single recipes in the editor)
- **Share** uses the phone/OS share sheet when available; otherwise downloads the portable file
  - Right-click / long-press Share → share full library
  - Saved list includes **Share library**

### Added
- `loadRecipesFromFile` / `shareRecipes` helpers in storage (native file → native text → download → clipboard fallbacks)
- Wiki + tests updated for Load / Share flows

## [1.0.4] — 2026-08-09

### Fixed
- **Import → Save** no longer creates a duplicate library slot (single-file import keeps the stable recipe id)
- Soap **presets** clear the active library slot so Save creates a new recipe instead of overwriting the loaded one
- Candle **Print** uses a clean batch sheet pop-up (parity with soap) and toasts if the popup is blocked
- App mode preference read/write is safer when `localStorage` is restricted

### Improved
- Save/load polish (soap + candle): notes chip on saved rows, active-slot styling, clearer recipe-slot hints, import summary toasts, write-error handling
- Toast tones (ok / warn / err) with longer dwell for long messages
- Mode toggle ↔ calculator tabpanel accessibility wiring
- Focus-visible styles on saved-load controls
- Candle recipe name `maxLength` 120 (parity with soap)

### Changed
- Soap oils: **weight and % both always editable** against a fixed **Total oils ceiling**
- Typing one oil’s weight or % updates **only that oil** — other oils and the ceiling are never auto-rewritten
- Results unlock when oil % = 100% **and** oil weights sum to Total oils
- Removed By weight / By % mode toggle (dual entry is the default)
- Optional **Scale weights to total** and **Apply % to weights** helpers

## [1.0.3] — 2026-07-31

### Changed
- Soap **default unit is ounces (oz)** for Total oils weight and oil amounts (same mass as the classic 1000 g everyday bar)
- Unit tabs still fully selectable: **g · oz · lb** — switching converts weights live

### Fixed
- **Mobile oil dropdowns** — oil rows stack full-width on phones so selects are no longer clipped or hard to open
- Safer small-screen padding / overflow on soap cards

## [1.0.2] — 2026-07-31

### Added
- Soap **unit tabs** g · oz · lb with live weight conversion
- Dedicated **Total oils weight** field (batch size)
- Oil entry modes: **By weight** (live %) and **By %** (weights from total)
- **% mode lock** — lye/water results stay locked until oil % totals 100% (with warning)
- **Custom** preset chip — blank recipe with **no oils/butters preloaded**
- **Custom recipe notes** field (saved and exported with the recipe)

### Fixed
- **Mobile wiki Back**: phone system Back / browser Back leaves the wiki (article → list → calculator) instead of exiting the app

### Docs
- Wiki soap UI + units articles updated for the weight-of-oils workflow
- README soap feature list refreshed

## [1.0.1] — 2026-07-31

### Improved
- **Mobile Craft Wiki** is one full page at a time (list ↔ article) instead of a split pane that felt cut in half on phones
- Esc hierarchy on phone: article → list → close wiki
- Wiki keyboard help article documents the phone navigation model
- **App icon**: Alien Purple handmade soap bar (ComfyUI) wired through PWA, favicon, header brand, Tauri desktop, and Android launcher

### Docs / CI
- GitHub Actions CI (install, test, production build) on push/PR to `main`
- README notes mobile wiki navigation

## [1.0.0] — 2026-07-31

### Added
- Dual-mode **Soap** and **Candle** calculators (Alien Purple UI)
- F1 Craft Wiki — 75 articles (app help + oils + waxes + process + safety)
- Recipe save/load, export/import, export-all library backup
- Vessel presets, scale/copy/print, oil/wax encyclopedia deep-links
- Installable PWA; Tauri Windows desktop (EXE/MSI); Capacitor Android APK
