# ESP32 clock enclosure

The assembled case measures **69.4 × 36.5 × 36.8 mm**. The display mounts in the **34 mm-deep shell**, and the ESP32 screws into four heat-set bosses on the solid lid. [Rendered preview](clock-esp-insert-lid-preview.png)

## Print parts

| File | Purpose |
| --- | --- |
| [Shell](clock-slim-body.stl) | Front window, tinted-film pocket, display guides, USB notch, and four insert bosses |
| [Display retainer](clock-slim-retainer.stl) | Clamps the display PCB against the film pocket |
| [ESP32 lid](clock-esp-insert-lid.stl) | One-piece lid with four tapered insert bosses for the ESP32 |

The STLs are oriented for printing. Print the shell viewing-face down, the lid outer-face down, and the display retainer with its raised screw seats facing up.

## Fit checks

- [ESP32 hole gauge](clock-esp-hole-fit.stl) is a 1.2 mm print with the **51.6 × 28.72 mm** board outline and estimated **47.1 × 23.35 mm** hole spacing. Align the edges and check that an M3 screw passes freely at all four corners.
- [Display fit coupon](clock-slim-fit.stl) checks the front opening, film recess, and display guides.
- [Display shims](clock-display-shims.stl) take up play if the retainer bottoms out. Use a matching pair on opposite bare PCB edges. The strip thicknesses run from **0.4 to 3.2 mm**.

## Assembly

1. Install four M3 heat-set inserts in the shell and four in the lid. The bores use a **4.1 mm pilot** for a **5 mm-long** insert. Seat the inserts flush with their bosses.
2. Drop a **50.6 × 20.6 mm** piece of tinted film into the **0.5 mm-deep** recess and place the display face against it. Fit the retainer with its raised screw seats toward the display and tighten the two **M3 × 6 mm** screws evenly until the display sits snug.
3. Set the ESP32 on the lid bosses with its USB port toward the sliding tabs. Fasten it with four **M3 × 6 mm** screws after checking that they pass freely through the PCB. The boss tops are **6.6 mm across** for reset-button clearance.
4. Connect and tuck the wires. Lower the cover with it shifted about **1.2 mm away from the USB side**, then slide it toward the USB opening to engage the tabs. Secure the other end with two **M3 × 6 mm** screws.

## Editable models

- [Shell, display retainer, coupon, and shims](clock-slim.scad)
- [ESP32 lid and hole gauge](clock-esp-insert-lid.scad)

Keep both source files together with [geometry.scad](geometry.scad). Select the part to export using the OpenSCAD Customizer.
