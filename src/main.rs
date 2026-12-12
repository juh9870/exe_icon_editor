use clap::Parser;
use editpe::Image;
use rootcause::bail;
use rootcause::option_ext::OptionExt;
use rootcause::prelude::ResultExt;
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs, iter, path};

/// Attaches an icon to a windows executable
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the windows executable
    #[arg(short = 'e', long)]
    executable: PathBuf,
    /// Path to the icon
    #[arg(short = 'i', long)]
    icon: PathBuf,
    /// Path to write modified executable to. If not specified, executable will be overridden in-place
    #[arg(short = 'o', long)]
    output: Option<PathBuf>,

    /// Do not create a tempfile and write to the output file directly
    ///
    /// This is useful when working with EXEs so large that a copy of them
    /// wouldn't fit on the drive
    ///
    /// Using this option WILL corrupt the executable if program gets
    /// interrupted or encounter any error during writing
    #[arg(long)]
    no_tempfile: bool,

    /// Prints license info and terminates with exit code 1
    #[arg(long)]
    licenses: bool
}

fn main() -> ExitCode {
    for arg in env::args_os() {
        if arg == "--licenses" {
            println!("{}", include_str!("../licenses.txt"));
            return ExitCode::FAILURE
        }
    }
    if let Err(err) = process() {
        eprint!("{err}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn process() -> rootcause::Result<()> {
    let args = Args::parse();

    let out_path = path::absolute(args.output.as_ref().unwrap_or(&args.executable))
        .context("Failed to convert output path to absolute")?;
    out_path
        .file_name()
        .context("Output path is not a valid file")?;

    let out_dir = out_path.parent().context("Output path can not be root")?;

    let exe_bytes = fs_err::read(&args.executable).context("Failed to read executable")?;
    let icon_bytes = fs_err::read(&args.icon).context("Failed to read icon file")?;

    let img = image::load_from_memory(&icon_bytes).context("Failed to parse icon image")?;

    let mut image = Image::parse(exe_bytes).context("Failed to parse executable metadata")?;
    let mut resources = image.resource_directory().cloned().unwrap_or_default();

    resources
        .set_main_icon(img)
        .context("Failed to set executable icon")?;

    image.set_resource_directory(resources)?;
    if args.no_tempfile {
        let mut f =
            fs_err::File::create(out_path).context("Failed to open output file for writing")?;
        image
            .write_writer(&mut f)
            .context("Failed to write output file. Executable is now most likely corrupted")?;
    } else {
        // generate random name
        let mut rng = fastrand::Rng::new();
        let name = iter::from_fn(|| Some(rng.alphanumeric()))
            .take(16)
            .collect::<String>();
        let tempfile = out_dir.join(name);
        if tempfile.exists() {
            bail!(
                "Random name picked for temporary file is already occupied, this is cosmically unlikely and likely means either RNG source or file system driver are broken"
            )
        }

        let mut f = fs_err::File::create(&tempfile).context("Failed to create temporary file")?;
        image
            .write_writer(&mut f)
            .context("Failed to write into temporary file")?;

        fs::rename(&tempfile, out_path)
            .context("Failed to rename temporary file into output file")?;
    }

    Ok(())
}
