module rounded_rectangle(w, h, radius) {
    hull() {
        for (x = [-1, 1], y = [-1, 1])
            translate([x * (w / 2 - radius), y * (h / 2 - radius)])
                circle(r = radius);
    }
}

module slab(w, h, radius, depth) {
    linear_extrude(height = depth) rounded_rectangle(w, h, radius);
}

module box_at(x, y, z, w, h, depth) {
    translate([x - w / 2, y - h / 2, z]) cube([w, h, depth]);
}
