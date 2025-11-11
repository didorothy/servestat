use std::{env, fs, io, path::Path};

fn copy_recursively(source: impl AsRef<Path>, destination: impl AsRef<Path>) -> io::Result<()> {
    // Create the destination directory if it doesn't exist
    fs::create_dir_all(&destination)?;

    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let filetype = entry.file_type()?;

        if filetype.is_dir() {
            // Recursively call for subdirectories
            copy_recursively(entry.path(), destination.as_ref().join(entry.file_name()))?;
        } else {
            // Copy files
            fs::copy(entry.path(), destination.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn main() {
    //let exe_path = env::current_exe().unwrap(); // NOTE: we want to panic if we cannot get the current executable.
    //let root_dir = exe_path.parent().unwrap();

    let cargo_manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let profile = env::var("PROFILE").unwrap();
    let out_dir = Path::new(&cargo_manifest_dir).join("target").join(&profile);
    let template_dir = Path::new("templates");

    let out_tmpl_dir = Path::new(&out_dir).join("templates");
    fs::create_dir_all(&out_tmpl_dir).expect("Failed to create template directory.");
    copy_recursively(template_dir, out_tmpl_dir).expect("Failed to copy templates.");
}
