//! Files in the plugin's data folder.
//!
//! The plugin sees the folder as `data`; on the host it is `plugins/data/<plugin name>/`.
//! Nothing outside it can be reached.

use std::{fs, io, path::PathBuf};

const DATA_DIR: &str = "data";
const TEMP_SUFFIX: &str = ".tmp";

fn path_of(file: &str) -> PathBuf {
    [DATA_DIR, file].iter().collect()
}

/// Tells "the folder is not there" apart from "the file is not there yet".
///
/// Both read as `NotFound`. The folder is missing when the plugin did not declare a file
/// permission, and then every later call would look like a first start.
pub fn check_folder() -> io::Result<()> {
    fs::read_dir(DATA_DIR).map(|_| ()).map_err(|error| {
        io::Error::new(error.kind(), format!("the data folder is not available ({error}); the plugin has to declare fs.write.data"))
    })
}

/// The text of a file, `None` when it was never written.
pub fn read(file: &str) -> io::Result<Option<String>> {
    match fs::read_to_string(path_of(file)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Replaces a file in one step: a crash while writing leaves the old content, not half a file.
pub fn write(file: &str, text: &str) -> io::Result<()> {
    let target = path_of(file);
    let temp = path_of(&format!("{file}{TEMP_SUFFIX}"));
    fs::write(&temp, text)?;
    fs::rename(&temp, &target)
}
