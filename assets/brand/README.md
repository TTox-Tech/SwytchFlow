# Brand asset inventory

[SwytchFlow](../../README.md) · [Handbook directory](../../docs/INDEX.md) · [Delivery plan and build status](../../docs/PLAN.md) · [Current state](../../docs/STATE.md)

The desktop embeds an SVG mark and two fonts. See the [font files and licenses](../../ui/fonts) and [synthetic screenshots](../../docs/screenshots). Maintain one record per future asset with owner, source, license, modification rights, source master, export sizes, accessible description and replacement history. Exclude private customer materials. Keep release-ready assets separate from exploratory drafts.

Use [Provisional visual language](BRAND.md) for presentation, [Intro and language guidance](copy/README-intro.md) for wording and [Visual review checklist](review/PR-checklist.md) for review. A product video requires synthetic records, captions, transcript and a static alternative.

## Referenced from
[SwytchDrive reference coverage](../../docs/COVERAGE.md) · [Provisional visual language](BRAND.md) · [Visual review checklist](review/PR-checklist.md)
# SwytchFlow  /  Brand pack 1.1

Open preview.html offline after downloading the full repository. Read Brand-guide.pdf next. The approved source is Icons/master.svg. Keep its shapes, spacing and .51 inner scale intact. The wordmark is outlined. Use capital S and F in one word.

- Logo — Choose on-dark for charcoal, on-light for light surfaces, mono-white for charcoal or mono-dark for white. SVG scales freely. PNG has real transparency. For print use the SVG with your printer’s colour proof.
- Icons — The transparent master has a square viewBox. Windows ICO contains 16, 32, 48, 128 and 256 px. The favicon contains 16, 32 and 48 px. At 16 px the internal strokes lose detail. Use 32 px or larger wherever possible. Prefer a dark tile for the orange mark.
- Design — Read Style.md and Colour.md. Import tokens.css, then set data-theme="dark" or "light" on the root element. Default is light. JSON groups shared values and two colour maps. Approval PNGs are UI design references.
- Voice — Copy.md contains both lengths, pitch, English and Hinglish options, and app messages.
- Launch — PNGs are ready at native size. Website hero 1440 × 900 is a static layout reference. Build the button as a live link to the approval walkthrough. Social share 1200 × 630, personal LinkedIn banner 1584 × 396, X header 1500 × 500, square 1080 × 1080 and pitch cover 1920 × 1080. Keep native aspect ratios. Check platform cropping before posting.
- Private beta target is 31 December 2026. Recheck the date before publication. Sample email addresses illustrate the UI. No live integrations are implied.

## Preliminary public search

A similar-sounding [Chrome extension](https://chromewebstore.google.com/detail/switchflow/akdkiikfdognkalddadepndpcfceapan) and [Australian company name](https://au.linkedin.com/company/switchflow-au) could cause confusion. The [toggle and check motif](https://iconpantry.com/icons/toggle-check) is also used in interface icon libraries. The distinctive element here is the paired internal stroke. An exact-name CRM search returned no clear match. This limited web search is not a reverse-image search or legal trademark clearance. Before filing, check names and devices in the US, UK and India with a trademark professional.

Contrast reference — [WCAG 2.2 contrast minimum](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum).

## Developer kit

- logos — Light and dark animated SVGs, static equivalents and GIFs. The repository header uses these SVGs. See Voice/README-intro.md for the markup. GIFs loop even when the OS requests reduced motion. Prefer the supplied picture element. Test the published page on the target host.
- Boards — Two comparison sheets in PNG and PDF. The locked design uses solid colours throughout.
- Design — Import components.css and apply class="sf" to the component container. Keep Fonts beside Design. The CSS loads the local fonts. Keep all OFL notices when redistributing. Use contrast.csv for pair reviews.
- UI — 20 outlined SVGs. Inline them for currentColor and add accessible text to the parent button.
- Voice — en.json provides app text. Use locale-aware plural selection and replace {count} with the actual count.
- review — Checklist.md for pull requests and Checklist.pdf for print.
- Tools — Run python3 Tools/animate.py to rebuild animated SVGs. Run python3 Tools/check.py to verify the kit. After deliberate token changes update CSS and run python3 Tools/check.py --export. The GIFs are captures of the original timeline.

## Release status

This pack illustrates the intended desktop product. The CLI pilot uses synthetic data and plaintext storage. The launch images, approval flows and copy are design materials for the target product. Verify shipped functionality, especially encryption, before publishing product claims. The preview never sends messages.
