use std::env;

#[derive(Debug)]
enum Category { Length, Mass, Temp, Volume, Speed }

fn category(u: &str) -> Option<Category> {
    match norm(u).as_str() {
        // length
        "mm" | "cm" | "m" | "km" | "in" | "ft" | "yd" | "mi" => Some(Category::Length),
        // mass
        "mg" | "g" | "kg" | "lb" | "oz" => Some(Category::Mass),
        // temperature
        "c" | "f" | "k" => Some(Category::Temp),
        // volume (base = liter)
        "ml" | "l" | "m3" | "gal" | "qt" | "pt" | "cup" | "floz" => Some(Category::Volume),
        // speed (base = mps)
        "mps" | "kmh" | "kph" | "kmph" | "mph" | "fts" | "ftps" | "knot" | "kt" => Some(Category::Speed),
        _ => None
    }
}

// ------ LENGTH (base = meter) ----------
fn to_base_length(v: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "mm" => 0.001, "cm" => 0.01, "m" => 1.0, "km" => 1000.0,
        "in" => 0.0254, "ft" => 0.3048, "yd" => 0.9144, "mi" => 1609.344,
        _ => return None
    };
    Some(v * f)
}
fn from_base_length(v_m: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "mm" => 1000.0, "cm" => 100.0, "m" => 1.0, "km" => 0.001,
        "in" => 39.37007874015748, "ft" => 3.280839895013123, "yd" => 1.0936132983377078, "mi" => 0.000621371192237334,
        _ => return None
    };
    Some(v_m * f)
}

// ---------- MASS (base = kilogram) ----------
fn to_base_mass(v: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "mg" => 1e-6, "g" => 1e-3, "kg" => 1.0, "lb" => 0.453_592_37, "oz" => 0.028_349_523_125,
        _ => return None
    };
    Some(v * f)
}
fn from_base_mass(v_kg: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "mg" => 1_000_000.0, "g" => 1000.0, "kg" => 1.0, "lb" => 2.204_622_621_848_776, "oz" => 35.273_961_949_580_41,
        _ => return None
    };
    Some(v_kg * f)
}

// ---------- TEMPERATURE (special) ----------
fn convert_temp(v: f64, from: &str, to: &str) -> Option<f64> {
    let from = norm(from);
    let to = norm(to);

    let c = match from.as_str() {
        "c" => v,
        "f" => (v - 32.0) * 5.0/9.0,
        "k" => v - 273.15,
        _ => return None
    };
    let out = match to.as_str() {
        "c" => c,
        "f" => c * 9.0/5.0 + 32.0,
        "k" => c + 273.15,
        _ => return None
    };
    Some(out)
}

// ---------- VOLUME (base = liter) ----------
fn to_base_volume(v: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "ml" => 0.001,        // milliliter to liter
        "l"  => 1.0,
        "m3" => 1000.0,       // cubic meter to liter
        "gal" => 3.785_411_784,      // US gallon -> L
        "qt"  => 0.946_352_946,      // US quart -> L
        "pt"  => 0.473_176_473,      // US pint -> L
        "cup" => 0.236_588_236_5,    // US cup -> L
        "floz"=> 0.029_573_529_5625, // US fluid ounce -> L
        _ => return None
    };
    Some(v * f)
}
fn from_base_volume(v_l: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "ml" => 1000.0,
        "l"  => 1.0,
        "m3" => 0.001,
        "gal" => 0.264_172_052_358_148_4,
        "qt"  => 1.056_688_209_432_593,
        "pt"  => 2.113_376_418_865_186,
        "cup" => 4.226_752_837_730_372,
        "floz"=> 33.814_022_701_843,
        _ => return None
    };
    Some(v_l * f)
}

// ---------- SPEED (base = meters per second) ----------
fn to_base_speed(v: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "mps" => 1.0,                          // meters per second
        "kmh" | "kph" | "kmph" => 1000.0/3600.0,    // km/h -> m/s
        "mph" => 1609.344/3600.0,              // miles per hour -> m/s
        "fts" | "ftps" => 0.3048,              // feet per second -> m/s
        "knot" | "kt" => 1852.0/3600.0,        // knot -> m/s
        _ => return None
    };
    Some(v * f)
}
fn from_base_speed(v_mps: f64, u: &str) -> Option<f64> {
    let f = match norm(u).as_str() {
        "mps" => 1.0,
        "kmh" | "kph" | "kmph" => 3600.0/1000.0,
        "mph" => 3600.0/1609.344,
        "fts" | "ftps" => 1.0/0.3048,
        "knot" | "kt" => 3600.0/1852.0,
        _ => return None
    };
    Some(v_mps * f)
}

// ---------- UTIL ----------
fn norm(u: &str) -> String {
    u.trim().to_lowercase()
}

fn print_usage() {
    eprintln!("usage: convert <value> <from_unit> <to_unit>");
    eprintln!("ex:    convert 12 in cm   | convert 100 F C   | convert 2 gal L   | convert 60 mph kmh");
    eprintln!("       convert --list  (show supported units)");
}

fn print_supported() {
    println!("Supported units by category:");
    println!("  Length:  mm, cm, m, km, in, ft, yd, mi");
    println!("  Mass:    mg, g, kg, lb, oz");
    println!("  Temp:    C, F, K");
    println!("  Volume:  mL, L, m3, gal (US), qt (US), pt (US), cup (US), floz (US)");
    println!("  Speed:   mps (m/s), kmh/kph/kmph, mph, fts/ftps, knot/kt");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // --list
    if args.len() == 2 && args[1] == "--list" {
        print_supported();
        return;
    }

    if args.len() != 4 {
        print_usage();
        std::process::exit(1);
    }

    let value: f64 = args[1].parse().unwrap_or_else(|_| {
        eprintln!("error: value must be a number"); std::process::exit(1);
    });
    let from = args[2].as_str();
    let to = args[3].as_str();

    let cat_from = category(from).unwrap_or_else(|| { eprintln!("unknown unit: {}", from); std::process::exit(1); });
    let cat_to   = category(to).unwrap_or_else(|| { eprintln!("unknown unit: {}", to); std::process::exit(1); });

     if std::mem::discriminant(&cat_from) != std::mem::discriminant(&cat_to) {
        eprintln!("error: cannot convert between categories ({:?} -> {:?})", cat_from, cat_to);
        std::process::exit(1);
    }

    let result = match cat_from {
        Category::Temp => convert_temp(value, from, to),
        Category::Length => to_base_length(value, from).and_then(|m| from_base_length(m, to)),
        Category::Mass   => to_base_mass(value, from).and_then(|kg| from_base_mass(kg, to)),
        Category::Volume => to_base_volume(value, from).and_then(|l| from_base_volume(l, to)),
        Category::Speed  => to_base_speed(value, from).and_then(|mps| from_base_speed(mps, to)),
    };

    match result {
        Some(v) => println!("{} {} = {} {}", value, from, v, to),
        None => { eprintln!("conversion not supported"); std::process::exit(1); }
    }
}
