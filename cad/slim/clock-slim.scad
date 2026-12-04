// Units are millimetres. The viewing face is at Z=0.
use <geometry.scad>

/* [Part] */
part = "assembly"; // [assembly,body,retainer,fit,shims]

/* [Display and film] */
display_face_w = 50.2;
display_face_h = 19.0;
display_pcb_w = 50.0;
display_pcb_h = 26.7;
display_face_to_pcb_back = 10.0;
// Shorten the guides without moving the film shelf or insert bosses.
display_guide_trim = 3.0;
shim_thicknesses = [0.4, 0.8, 1.2, 1.6, 2.0, 2.4, 2.8, 3.2];
window_w = 49.0;
window_h = 17.6;
film_blank_w = 50.6;
film_blank_h = 20.6;
film_thickness = 0.25;
film_depth_clearance = 0.25;

/* [ESP32 and USB] */
// Reference dimensions used to size the shell footprint.
esp_length = 54.4;
esp_width = 27.9;
esp_standoff = 4.0;
esp_component_clearance = 10.0;
usb_notch_width = 15;
usb_notch_depth = 13;
usb_notch_y = 0;

/* [Shell and fasteners] */
body_depth = 34.0;
wall = 2.2;
bezel = 1.6;
lid_thickness = 2.8;
retainer_thickness = 2.4;
// Lower the shell bosses to give the original retainer room to clamp the PCB.
retainer_boss_drop = 0.8;
retainer_head_clearance = 6.6;
retainer_head_height = 3.0;
board_clearance = 0.45;
insert_pilot = 4.1;
insert_length = 5.0;
screw_clearance = 3.4;

/* [Hidden] */
$fn = 40;
epsilon = 0.02;
corner_radius = 3.6;
boss_r = max(3.7, insert_pilot / 2 + 1.6);
display_w = max(display_face_w, display_pcb_w);
display_h = max(display_face_h, display_pcb_h);
film_plane = bezel + film_thickness + film_depth_clearance;
display_back_z = film_plane + display_face_to_pcb_back;
key_travel = 1.2;
key_width = 3.2;
key_ys = [usb_notch_y - usb_notch_width / 2 - 3.1,
          usb_notch_y + usb_notch_width / 2 + 3.1];
pcb_guide_w = display_w + 2 * board_clearance;
retainer_x = pcb_guide_w / 2 + boss_r;
retainer_w = 2 * (retainer_x + screw_clearance / 2 + 1.1);
retainer_h = display_h + 4.0;
retainer_seat_z = display_back_z - retainer_thickness - retainer_boss_drop;
retainer_bore_depth = 8 - retainer_boss_drop;
body_w = max(retainer_w + 2 * (wall + board_clearance),
             esp_length + 2 * boss_r + wall + key_travel + 1.2);
body_h = max(esp_width + 4.2, retainer_h + 2 * board_clearance) + 2 * wall;
inner_x = body_w / 2 - wall;
screw_x = -body_w / 2 + boss_r + 0.25;
screw_y = body_h / 2 - boss_r - 1.0;
esp_usb_x = inner_x - 0.5;
esp_center_x = esp_usb_x - esp_length / 2;

function slim_body_depth() = body_depth;

assert(window_w < film_blank_w && window_h < film_blank_h,
       "Film must overlap all four sides of the window.");
assert(film_blank_w + 0.4 <= pcb_guide_w,
       "Film must pass between the display guides.");
assert(display_guide_trim >= 0 && display_guide_trim < display_face_to_pcb_back - 0.25,
       "Guide trim must leave a positive guide height.");
assert(esp_center_x - esp_length / 2 - key_travel >= screw_x + boss_r + 0.2,
       "Increase body width for clearance while sliding the cover.");
assert(display_back_z + max(retainer_thickness, retainer_head_height) + board_clearance
       <= body_depth - esp_standoff - esp_component_clearance,
       "Increase body_depth for more clearance between the ESP32 and retainer screws.");
assert(retainer_seat_z > max(retainer_bore_depth, insert_length + 0.35) + epsilon,
       "Display stack is too shallow for the retainer inserts.");
assert(retainer_boss_drop >= 0 && retainer_boss_drop <= 1.0 && retainer_boss_drop < display_guide_trim + 0.25,
       "The boss drop must preserve screw engagement and clearance above the guides.");
assert(esp_standoff >= 3.5, "The rear tabs need clearance under the ESP32.");
assert(max(abs(key_ys[0]), abs(key_ys[1])) + key_width / 2 + 0.25 < body_h / 2 - wall,
       "Reduce the USB notch offset or width to clear the sliding tabs.");

module screw_positions() {
    for (y = [-screw_y, screw_y]) translate([screw_x, y, 0]) children();
}

module retainer_screw_positions() {
    for (x = [-retainer_x, retainer_x]) translate([x, 0, 0]) children();
}

module heat_set_hole(top, screw_depth = 8) {
    translate([0, 0, top - screw_depth]) cylinder(d = screw_clearance, h = screw_depth + epsilon);
    translate([0, 0, top - insert_length - 0.35])
        cylinder(d = insert_pilot, h = insert_length + 0.35 + epsilon);
    translate([0, 0, top - 0.5])
        cylinder(d1 = insert_pilot, d2 = insert_pilot + 0.9, h = 0.5 + epsilon);
}

module display_guides() {
    guide_depth = display_face_to_pcb_back - 0.25 - display_guide_trim;
    for (side = [-1, 1], y = [-display_pcb_h / 2 + 4, display_pcb_h / 2 - 4])
        box_at(side * (pcb_guide_w / 2 + 0.8), y,
               film_plane - epsilon, 1.6, 4, guide_depth);
    for (side = [-1, 1], x = [-display_pcb_w / 2 + 6, display_pcb_w / 2 - 6])
        box_at(x, side * (display_h / 2 + board_clearance + 0.8),
               film_plane - epsilon, 5, 1.6, guide_depth);
}

module body() {
    difference() {
        union() {
            difference() {
                slab(body_w, body_h, corner_radius, body_depth);
                translate([0, 0, film_plane])
                    slab(body_w - 2 * wall, body_h - 2 * wall,
                         corner_radius - wall, body_depth - film_plane + epsilon);
            }
            screw_positions() cylinder(r = boss_r, h = body_depth);
            retainer_screw_positions() cylinder(r = boss_r, h = retainer_seat_z);
            display_guides();
        }
        translate([0, 0, -epsilon]) slab(window_w, window_h, 0.9, film_plane + 2 * epsilon);
        box_at(0, 0, bezel, film_blank_w + 0.4, film_blank_h + 0.4, film_plane - bezel + epsilon);
        screw_positions() heat_set_hole(body_depth);
        retainer_screw_positions() heat_set_hole(retainer_seat_z, retainer_bore_depth);
        box_at(body_w / 2, usb_notch_y, body_depth - usb_notch_depth,
               wall * 4, usb_notch_width, usb_notch_depth + epsilon);
        // The short recesses inside the USB wall receive the cover's two sliding tabs.
        for (y = key_ys)
            box_at(inner_x + 0.42, y, body_depth - 3.45, 1.44, key_width + 0.5, 2.65);
    }
}

module sliding_tabs() {
    for (y = key_ys)
        translate([inner_x, y + key_width / 2, lid_thickness - epsilon])
            rotate([90, 0, 0]) linear_extrude(height = key_width)
                polygon([[-1.65, 0], [-0.3, 0], [-0.3, 1], [0.85, 2.15],
                         [0.85, 3.2], [-1.65, 3.2]]);
}

module retainer() {
    // Print rear face down. The screw seats step toward the screen to clear the ESP32.
    seat_outer_extent = screw_clearance / 2 + 0.95;
    difference() {
        union() {
            slab(retainer_w, retainer_h, 2.5, retainer_thickness);
            for (side = [-1, 1])
                box_at(side * (retainer_x + (seat_outer_extent - boss_r) / 2), 0,
                       retainer_thickness - epsilon, boss_r + seat_outer_extent,
                       retainer_head_clearance + 1.4, retainer_thickness + epsilon);
        }
        box_at(0, 0, -epsilon, pcb_guide_w, display_pcb_h - 2.4, retainer_thickness + 2 * epsilon);
        retainer_screw_positions() {
            translate([0, 0, -epsilon])
                cylinder(d = retainer_head_clearance, h = retainer_thickness + epsilon);
            translate([0, 0, -epsilon]) cylinder(d = screw_clearance, h = 2 * retainer_thickness + 2 * epsilon);
        }
        screw_positions()
            translate([0, 0, -epsilon]) cylinder(r = boss_r + board_clearance, h = retainer_thickness + 2 * epsilon);
    }
}

module fitted_retainer(z_offset = 0) {
    translate([0, 0, display_back_z + retainer_thickness + z_offset])
        mirror([0, 0, 1]) retainer();
}

module fit_coupon() {
    intersection() {
        body();
        box_at(0, 0, -epsilon, display_w + 6, display_h + 5, film_plane + 0.6);
    }
}

module display_shims() {
    // Two strips per thickness. Place a matching pair on opposite bare PCB edges.
    for (i = [0 : len(shim_thicknesses) - 1], y = [0, 13])
        box_at(i * 4, y, 0, 1.6, 10, shim_thicknesses[i]);
}

if (part == "body") body();
if (part == "retainer") retainer();
if (part == "fit") fit_coupon();
if (part == "shims") display_shims();
if (part == "assembly") {
    color("dimgray") body();
    color("gray") fitted_retainer(z_offset = 7);
    color([0.22, 0.15, 0.20, 0.55]) box_at(0, 0, bezel, film_blank_w, film_blank_h, film_thickness);
}
