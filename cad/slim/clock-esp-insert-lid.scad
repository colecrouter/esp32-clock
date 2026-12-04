// Solid replacement lid with integral heat-set insert bosses at the ESP32 holes.
// Dimensions are in millimetres. The shell and display retainer are reused.
use <geometry.scad>
use <clock-slim.scad>

/* [Part] */
part = "preview"; // [preview,lid,gauge]

/* [Board] */
pcb_length = 51.6;
pcb_width = 28.72;
pcb_thickness = 1.6;
// Center spacing from the average of the inside and outside measurements.
pcb_hole_pitch_x = 47.1;
pcb_hole_pitch_y = 23.35;
// Optional coordinates measured from the USB end and the same long edge.
pcb_holes_override = [];
// Smaller hole diameter inferred from the edge measurements. Check actual screw fit.
pcb_hole_diameter = 4.4;
pcb_usb_end_x = 31.0;
standoff = 4.6;

/* [Board fasteners] */
// Match these dimensions to the inserts used for the PCB screws.
pcb_screw_diameter = 3.0;
pcb_screw_length = 6.0;
insert_pilot = 4.1;
insert_length = 5.0;

/* [Hidden] */
$fn = 48;
eps = 0.02;
shell_w = 69.4;
shell_h = 36.5;
shell_d = slim_body_depth();
shell_wall = 2.2;
lid_t = 2.8;
corner_r = 3.6;
cover_slide = 1.2;
boss_top = lid_t + standoff;
boss_wall = 1.2;
boss_r = insert_pilot / 2 + boss_wall + 0.45;
boss_top_r = boss_r - 0.4;
insert_bore_depth = max(insert_length + 0.35, pcb_screw_length - pcb_thickness + 0.6);
max_boss_x = shell_w / 2 - shell_wall - 0.35;
max_boss_y = shell_h / 2 - shell_wall - 0.35;
pcb_x = pcb_usb_end_x - pcb_length / 2;
pcb_holes = len(pcb_holes_override) > 0 ? pcb_holes_override :
    [for (x = [-1, 1], y = [-1, 1])
        [(pcb_length + x * pcb_hole_pitch_x) / 2, (pcb_width + y * pcb_hole_pitch_y) / 2]];

function hole_x(hole) = pcb_usb_end_x - hole[0];
function hole_y(hole) = hole[1] - pcb_width / 2;

assert(len(pcb_holes) == 4, "Enter four PCB hole centers.");
assert(part != "lid" || pcb_hole_diameter >= pcb_screw_diameter + 0.15,
       "Choose PCB screws that pass freely through the measured mounting holes.");
assert(boss_top - insert_bore_depth >= 1.4,
       "Leave at least 1.4 mm of material below the blind insert bores.");

module tapered_insert_boss() {
    // Narrow the PCB end for reset-button clearance and keep the full root at the lid.
    rotate_extrude()
        polygon([[0, 0], [boss_r, 0], [boss_r, standoff * 0.35 + eps],
                 [boss_top_r, standoff * 0.55 + eps], [boss_top_r, standoff + eps],
                 [0, standoff + eps]]);
}

module board_insert_bosses() {
    intersection() {
        union() {
            for (hole = pcb_holes) {
                x = hole_x(hole);
                y = hole_y(hole);
                assert(hole[0] > 0 && hole[0] < pcb_length && hole[1] > 0 && hole[1] < pcb_width,
                       str("Hole ", hole, " must be inside the PCB outline."));
                assert(abs(x) + insert_pilot / 2 + boss_wall <= max_boss_x &&
                       abs(y) + insert_pilot / 2 + boss_wall <= max_boss_y,
                       str("Hole ", hole, " leaves too little boss wall in this shell."));
                translate([x, y, lid_t - eps]) tapered_insert_boss();
            }
        }
        box_at(0, 0, lid_t - 2 * eps, 2 * max_boss_x, 2 * max_boss_y, standoff + 3 * eps);
    }
}

module insert_lid() {
    difference() {
        union() {
            slab(shell_w, shell_h, corner_r, lid_t);
            sliding_tabs();
            board_insert_bosses();
        }
        screw_positions()
            translate([0, 0, -eps]) cylinder(d = 3.4, h = lid_t + 2 * eps);
        for (hole = pcb_holes) {
            translate([hole_x(hole), hole_y(hole), boss_top - insert_bore_depth])
                cylinder(d = insert_pilot, h = insert_bore_depth + eps);
            translate([hole_x(hole), hole_y(hole), boss_top - 0.45])
                cylinder(d1 = insert_pilot, d2 = insert_pilot + 0.7, h = 0.45 + eps);
        }
    }
}

module fitted_insert_lid(slide = 0, lift = 0) {
    translate([slide, 0, shell_d + lid_t + lift]) mirror([0, 0, 1]) insert_lid();
}

module pcb_fit_gauge() {
    gauge_t = 1.2;
    difference() {
        translate([pcb_x, 0, 0]) slab(pcb_length, pcb_width, 1.2, gauge_t);
        box_at(pcb_x, 0, -eps, pcb_length - 15, pcb_width - 14, gauge_t + 2 * eps);
        for (hole = pcb_holes)
            translate([hole_x(hole), hole_y(hole), -eps])
                cylinder(d = pcb_screw_diameter + 0.4, h = gauge_t + 2 * eps);
    }
}

if (part == "lid") insert_lid();
if (part == "gauge") pcb_fit_gauge();
if (part == "preview") {
    color("dimgray") body();
    color("silver") fitted_retainer();
    color("lightsteelblue") fitted_insert_lid(lift = 17);
    color("seagreen", 0.45)
        box_at(pcb_x, 0, shell_d - standoff - pcb_thickness + 17, pcb_length, pcb_width, pcb_thickness);
}
