# Motion, scroll and surfaces

- Shared buttons, navigation segments and selectable controls have a 1px pressed depth and short opacity/color transitions. Their layout boxes remain stable.
- Page changes use a 120ms fade without moving the entire page layout. Dialogs, notifications and collection menus use small slide entrances; modal backdrops fade and dialogs unmount after a 120ms exit. A closing modal blocks repeated pointer/keyboard submissions and restores trigger focus.
- Toasts fade/slide within their existing three-second lifetime. Their countdown and smooth scrolling update at about 60Hz while active; idle polling does not force repainting.
- Wheel and trackpad scrolling both use native GPUI scroll handling without a second easing loop or whole-view notifications. Nested scrollers yield at their boundaries. Gallery wheel zoom stays separate.
- Main pages reset their scroll target on navigation. Mod result pages and selected-detail identities use fresh handles. Closing forms discards modal handles so reopened forms do not inherit an old scroll target.
- Cards use a nearly opaque tinted gradient without backdrop blur; floating panels use 10px blur, with a 3px backdrop behind dialogs. Text, inputs and resource images are not blurred.
- Disabling animations sets GPUI reduced motion and closes dialogs without an exit delay. Static hover/pressed feedback remains.

Validation: `cargo test -p dawn-ui --lib` includes theme surface and existing gallery/localization checks. MSI visual acceptance should cover repeated hover/press/release, dialog open/close, notifications, nested wheel scrolling, a trackpad and animations disabled. No Computer Use testing is performed.


Mod pages cache the catalog, receipt status and validated image paths using scan generation, instance, locale, dismissal state and archive identities. Import explicitly invalidates the cache even when repairing the same archive. Scrolling, hover, selection and toast frames reuse these results instead of reopening image files or receipts. Refresh/install/update/uninstall and instance changes invalidate through the source identities. Validate switching instances, importing updates and repairing an image after a missing-file scan in addition to scrolling.
