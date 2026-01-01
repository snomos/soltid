use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand};
use lokaltid::{calculate_solar_time, BoundingBox, Coordinate, DMS};

#[derive(Parser)]
#[command(name = "lokaltid")]
#[command(about = "Calculate solar time based on geographic coordinates", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Calculate solar time for decimal degree coordinates
    Decimal {
        /// Latitude in decimal degrees (-90 to +90)
        #[arg(short = 'a', long)]
        lat: f64,

        /// Longitude in decimal degrees (-180 to +180)
        #[arg(short = 'o', long)]
        lon: f64,

        /// UTC time (ISO 8601 format). If not provided, uses current time
        #[arg(short, long)]
        utc: Option<String>,

        /// Show verbose output with detailed information
        #[arg(short, long)]
        verbose: bool,
    },

    /// Calculate solar time for DMS (Degrees, Minutes, Seconds) coordinates
    Dms {
        /// Latitude degrees
        #[arg(long)]
        lat_deg: i32,

        /// Latitude minutes
        #[arg(long)]
        lat_min: u8,

        /// Latitude seconds
        #[arg(long)]
        lat_sec: f64,

        /// Longitude degrees
        #[arg(long)]
        lon_deg: i32,

        /// Longitude minutes
        #[arg(long)]
        lon_min: u8,

        /// Longitude seconds
        #[arg(long)]
        lon_sec: f64,

        /// UTC time (ISO 8601 format). If not provided, uses current time
        #[arg(short, long)]
        utc: Option<String>,

        /// Show verbose output with detailed information
        #[arg(short, long)]
        verbose: bool,
    },

    /// Calculate solar time for a bounding box (uses center point)
    Bbox {
        /// Minimum latitude
        #[arg(long)]
        min_lat: f64,

        /// Minimum longitude
        #[arg(long)]
        min_lon: f64,

        /// Maximum latitude
        #[arg(long)]
        max_lat: f64,

        /// Maximum longitude
        #[arg(long)]
        max_lon: f64,

        /// UTC time (ISO 8601 format). If not provided, uses current time
        #[arg(short, long)]
        utc: Option<String>,

        /// Show verbose output with detailed information
        #[arg(short, long)]
        verbose: bool,
    },

    #[cfg(target_os = "macos")]
    /// Get current GPS location and calculate solar time (macOS only)
    Gps {
        /// UTC time (ISO 8601 format). If not provided, uses current time
        #[arg(short, long)]
        utc: Option<String>,

        /// Show verbose output with detailed information
        #[arg(short, long)]
        verbose: bool,
    },
}

fn parse_utc_time(utc_str: Option<String>) -> Result<DateTime<Utc>, chrono::ParseError> {
    match utc_str {
        Some(s) => s.parse::<DateTime<Utc>>(),
        None => Ok(Utc::now()),
    }
}

fn print_result(
    coord: &Coordinate,
    utc_time: DateTime<Utc>,
    verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let solar_time = calculate_solar_time(coord, utc_time);

    if verbose {
        println!("═══════════════════════════════════════════════════");
        println!("Position:       {}", coord);
        println!(
            "Decimal coords: {:.6}°, {:.6}°",
            coord.latitude, coord.longitude
        );
        println!("───────────────────────────────────────────────────");
        println!("UTC time:       {}", utc_time.format("%Y-%m-%d %H:%M:%S%.3f"));
        println!("Solar offset:   {}", solar_time.offset_string());
        println!(
            "                ({:.6} minutes)",
            solar_time.offset_minutes()
        );
        println!("Solar time:     {}", solar_time.time.format("%Y-%m-%d %H:%M:%S%.3f"));
        println!("═══════════════════════════════════════════════════");
    } else {
        println!("Position:     {}", coord);
        println!("UTC:          {}", utc_time.format("%H:%M:%S"));
        println!("Offset:       {}", solar_time.offset_string());
        println!("Solar time:   {}", solar_time.time.format("%H:%M:%S%.3f"));
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Decimal {
            lat,
            lon,
            utc,
            verbose,
        } => {
            let coord = Coordinate::new(lat, lon);
            let utc_time = parse_utc_time(utc)?;
            print_result(&coord, utc_time, verbose)?;
        }

        Commands::Dms {
            lat_deg,
            lat_min,
            lat_sec,
            lon_deg,
            lon_min,
            lon_sec,
            utc,
            verbose,
        } => {
            let lat_dms = DMS::new(lat_deg, lat_min, lat_sec);
            let lon_dms = DMS::new(lon_deg, lon_min, lon_sec);
            let coord = Coordinate::from_dms(lat_dms, lon_dms);
            let utc_time = parse_utc_time(utc)?;
            print_result(&coord, utc_time, verbose)?;
        }

        Commands::Bbox {
            min_lat,
            min_lon,
            max_lat,
            max_lon,
            utc,
            verbose,
        } => {
            let bbox = BoundingBox::new(min_lat, min_lon, max_lat, max_lon);
            let center = bbox.center();
            let utc_time = parse_utc_time(utc)?;

            if verbose {
                println!("Bounding box: ({}, {}) to ({}, {})", min_lat, min_lon, max_lat, max_lon);
                println!("Center point: {}", center);
                println!();
            }

            print_result(&center, utc_time, verbose)?;
        }

        #[cfg(target_os = "macos")]
        Commands::Gps { utc: _, verbose: _ } => {
            eprintln!("GPS support on macOS requires additional setup.");
            eprintln!("To use GPS, you need to:");
            eprintln!("1. Add core-location dependency to Cargo.toml");
            eprintln!("2. Configure location permissions in Info.plist");
            eprintln!("3. Rebuild the application");
            eprintln!();
            eprintln!("For now, please use decimal or dms commands with known coordinates.");
            std::process::exit(1);
        }
    }

    Ok(())
}
