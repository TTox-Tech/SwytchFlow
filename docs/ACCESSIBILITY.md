# Accessibility acceptance

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

Target WCAG 2.2 AA for relevant surfaces. This is a design target. No conformance claim is made. Reference [WCAG 2.2](https://www.w3.org/TR/WCAG22/).

## Manual proof
Complete setup, quote review, denial, correction, export and recovery using only a keyboard. Confirm logical focus order, visible focus and return after dialogs. Check screen-reader names and state announcements. Ensure progress updates do not repeatedly interrupt reading. Test a long approval with the composer visible.

Check 200% text zoom, narrow reflow, reduced motion, contrast, captions and a transcript alternative. Never rely on red or green alone. Read amount, currency, date and recipient in a clear order. Test Devanagari, Latin and mixed-language names without clipping. Include disabled, loading, revoked and stale states.

## Evidence
Combine automated structural checks with keyboard, screen-reader and user testing. Record platform and assistive technology versions plus the exact blocked step. A screenshot alone cannot close this check. [Design evidence register](ux/STATUS.md) owns per-screen evidence.

Research question · [R29 · Access](research/R29.md)

## Referenced from
