# Motion, scroll and surfaces

- Shared buttons, navigation segments and selectable controls have a 1px pressed depth and short opacity/color transitions. Their layout boxes remain stable.
- Page changes use a 220ms fade and 10px relative offset. Dialogs, notifications and collection menus use small slide entrances; modal backdrops fade and dialogs unmount after a 120ms exit. A closing modal blocks repeated pointer/keyboard submissions and restores trigger focus.
- Toasts fade/slide within their existing three-second lifetime. Their countdown and smooth scrolling update at about 60Hz while active; idle polling does not force repainting.
- Wheel-driven vertical scrollers ease toward a bounded target; reversing direction changes the target immediately. Precise pixel input from trackpads keeps native continuous scrolling. Nested scrollers yield at their boundaries. Gallery wheel zoom stays separate.
- Main pages reset their scroll target on navigation. Mod result pages and selected-detail identities use fresh handles. Closing forms discards modal handles so reopened forms do not inherit an old scroll target.
- Cards use a nearly opaque tinted gradient with 5px backdrop blur; floating panels use 10px blur, with a 3px backdrop behind dialogs. Text, inputs and resource images are not blurred.
- Disabling animations sets GPUI reduced motion, settles wheel scrolling immediately and closes dialogs without an exit delay. Static hover/pressed feedback remains.

Validation: `cargo test -p dawn-ui --lib` includes scroll convergence, reversal/no-overshoot and existing gallery/localization checks. MSI visual acceptance should cover repeated hover/press/release, dialog open/close, notifications, nested wheel scrolling, a trackpad and animations disabled. No Computer Use testing is performed.
