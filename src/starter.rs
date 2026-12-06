//! The starting database: a common set of router bits with conservative cutting data, exactly
//! the set Carvepath's Tool Database panel offers when you make a new database from the starter
//! set. Mirrors `carvepath` 0.2.4's `carvepath_engine::library::starter()` tool for tool and
//! number for number, so a database made here is the one Carvepath would have made.
//!
//! The figures are conservative starting points, not manufacturer data: check them against the
//! bit maker's before cutting anything precious.

use crate::db::{Cutting, Extra, Geometry, Group, LibTool, Library, Number, ToolKind, VERSION};

const MACHINE: &str = "My router";

/// A new database with the starter set of tools.
pub fn starter() -> Library {
    // (material, chip load per tooth at 6.35 mm, pass depth as a fraction of the diameter)
    const MATERIALS: [(&str, f64, f64); 5] = [
        ("Softwood", 0.08, 0.5),
        ("Hardwood", 0.06, 0.35),
        ("MDF", 0.09, 0.5),
        ("Acrylic", 0.05, 0.3),
        ("Aluminium", 0.025, 0.15),
    ];
    let rpm = 18000.0;

    let cutting = |g: &Geometry, stepover: f64| -> Vec<Cutting> {
        MATERIALS
            .iter()
            .map(|(m, chip, depth)| {
                // Chip load scales with the diameter; tiny tools are held to a floor.
                let size = match g.kind {
                    ToolKind::VBit | ToolKind::TaperedBallNose => 6.35,
                    _ => g.diameter,
                };
                let chip = chip * (size / 6.35).clamp(0.4, 2.0);
                let feed = (rpm * g.flutes as f64 * chip / 10.0).round() * 10.0;
                let pd = match g.kind {
                    ToolKind::VBit | ToolKind::TaperedBallNose => (depth * 6.35).max(0.5),
                    _ => (depth * g.diameter).max(0.3),
                };
                Cutting {
                    material: m.to_string(),
                    machine: MACHINE.to_string(),
                    pass_depth: (pd * 100.0).round() / 100.0,
                    stepover,
                    rpm,
                    feed,
                    plunge_feed: (feed * 0.3 / 10.0).round() * 10.0,
                    extra: Extra::new(),
                }
            })
            .collect()
    };

    let mut lib = Library {
        version: VERSION,
        materials: MATERIALS.iter().map(|m| m.0.to_string()).collect(),
        machines: vec![MACHINE.to_string()],
        groups: Vec::new(),
        extra: Extra::new(),
    };

    let em = |d: f64, fl: f64| Geometry { kind: ToolKind::EndMill, diameter: d, flutes: 2, flute_length: fl, ..Geometry::default() };
    type Starter = (&'static str, Geometry, f64, &'static str);
    let set: [(&str, Vec<Starter>); 6] = [
        (
            "End Mills",
            vec![
                ("1/8 in end mill", em(3.175, 12.7), 0.4, "2-flute upcut"),
                ("1/4 in end mill", em(6.35, 25.4), 0.4, "2-flute upcut"),
                ("6 mm end mill", em(6.0, 22.0), 0.4, "2-flute upcut"),
            ],
        ),
        (
            "Ball Nose",
            vec![
                ("1/8 in ball nose", Geometry { kind: ToolKind::BallNose, diameter: 3.175, flutes: 2, flute_length: 12.7, ..Geometry::default() }, 0.1, ""),
                ("1/4 in ball nose", Geometry { kind: ToolKind::BallNose, diameter: 6.35, flutes: 2, flute_length: 25.4, ..Geometry::default() }, 0.1, ""),
                (
                    "1/4 in bull nose r1",
                    Geometry { kind: ToolKind::BullNose, diameter: 6.35, corner_radius: 1.0, flutes: 2, flute_length: 19.0, ..Geometry::default() },
                    0.2,
                    "corner radius 1 mm",
                ),
            ],
        ),
        (
            "Tapered Ball Nose",
            vec![(
                "1/16 in tapered ball nose",
                Geometry { kind: ToolKind::TaperedBallNose, diameter: 6.35, angle_deg: 7.2, tip_radius: 0.79375, flutes: 2, flute_length: 25.4, ..Geometry::default() },
                0.08,
                "1/32 in tip radius, 3.6 degrees per side, 1/4 in shank",
            )],
        ),
        (
            "V-Bits",
            vec![
                ("60 deg V-bit", Geometry { kind: ToolKind::VBit, diameter: 12.7, angle_deg: 60.0, flutes: 2, flute_length: 11.0, ..Geometry::default() }, 0.2, "1/2 in"),
                ("90 deg V-bit", Geometry { kind: ToolKind::VBit, diameter: 12.7, angle_deg: 90.0, flutes: 2, flute_length: 6.35, ..Geometry::default() }, 0.2, "1/2 in"),
            ],
        ),
        (
            "Engraving",
            vec![(
                "30 deg engraver 0.2 mm tip",
                Geometry { kind: ToolKind::VBit, diameter: 3.175, angle_deg: 30.0, tip_diameter: 0.2, flutes: 1, flute_length: 5.5, ..Geometry::default() },
                0.2,
                "",
            )],
        ),
        (
            "Drills",
            vec![
                ("3 mm drill", Geometry { kind: ToolKind::Drill, diameter: 3.0, angle_deg: 118.0, flutes: 2, flute_length: 30.0, ..Geometry::default() }, 0.4, ""),
                ("6 mm drill", Geometry { kind: ToolKind::Drill, diameter: 6.0, angle_deg: 118.0, flutes: 2, flute_length: 50.0, ..Geometry::default() }, 0.4, ""),
            ],
        ),
    ];

    let mut number = 0;
    for (group, tools) in set {
        let mut g = Group { name: group.to_string(), ..Group::default() };
        for (name, geometry, stepover, notes) in tools {
            number += 1;
            let mut t = LibTool {
                id: String::new(),
                name: name.to_string(),
                notes: notes.to_string(),
                cutting: cutting(&geometry, stepover),
                geometry,
                numbers: vec![Number::new(MACHINE, number)],
                units: None,
                extra: Extra::new(),
            };
            t.id = lib.fresh_id(name);
            g.tools.push(t);
        }
        lib.groups.push(g);
    }
    lib
}