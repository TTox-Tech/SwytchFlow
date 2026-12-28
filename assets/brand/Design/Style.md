# Desktop interface

## Fonts and licences

Use Proza Libre SemiBold 600 for headings, Noto Sans Regular 400 for copy and Bold 700 for labels. Install locally before building. Each family uses SIL Open Font License 1.1. The logo already contains outlines.

- [Proza Libre licence](https://github.com/google/fonts/blob/main/ofl/prozalibre/OFL.txt)
- [Noto Sans licence](https://github.com/google/fonts/blob/main/ofl/notosans/OFL.txt)
- [Noto Sans Devanagari licence](https://github.com/google/fonts/blob/main/ofl/notosansdevanagari/OFL.txt)

For Hindi use Noto Sans Devanagari 400/600/700. Allow at least 1.5 line height and test marks above and below the line. Example — आपकी मंज़ूरी के बाद ही जवाब भेजा जाएगा।

Role | Size / line in px | Weight
---|---|---
Caption | 12 / 16 | 400
Field label | 14 / 20 | 700
Body | 16 / 24 | 400
Button | 16 / 24 | 700
Card heading | 24 / 32 | 600
Page title | 36 / 44 | 600
Campaign heading | 56 / 64 | 600

## Components

Use a 4 px grid. Allow 8 px between related controls, 12 px between label groups, 16 px inside compact lists, 24 px inside cards and 32 px between sections. Use 48 or 64 px for outer margins.

- Buttons have a 44 px minimum height, 16 px horizontal padding and 8 px radius. Use brand fill and on-brand text for one primary action. Outline secondary controls. Underline the label on hover. Inset a 2 px on-brand stroke on press. Show a 2 px brand focus ring separated by a 3 px surface gap. Disabled controls keep muted text on surface and explain why.
- Inputs have a persistent label, 48 px minimum height, 12 px inset, 8 px radius and 1 px border. Keep entered text on error. Add the error colour, a short explanation and a correction. Use the same focus ring as buttons.
- Cards use surface, a 1 px border, 16 px corners and no shadow. The large campaign illustration scales these dimensions. Icons use a 20 px grid, 2 px rounded strokes and text labels. Keep 44 px hit areas.
- Suggested deal stages are New, Contacted, Meeting, Proposal, Won and Lost. Show words on every stage. Use info for active, success for Won and muted for Lost. Reserve error for failures. Move to Contacted only after a confirmed send or a user update.

## Approval card

Show action type, recipient, complete editable content and current status before controls. For a meeting show time zone and guests. For a payment link show amount, currency and recipient. Split different outgoing actions into separately reviewed cards. Use explicit verbs such as Approve and send or Approve and invite. Edit returns to review. Skip leaves the action unsent. Never preselect approval or send from a global Enter shortcut. While sending, prevent duplicate clicks. Report success only on confirmation. See both approval PNGs for reference.
