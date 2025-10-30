use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::datastore::localfs;

pub fn _create_new_raw_data<T: Serialize, S: Into<String>>(
    app_data_path: &PathBuf,
    child_list: Vec<S>,
    raw: T,
) -> (T, PathBuf) {
    let final_path = localfs::build_tree_for_file(app_data_path, child_list);

    serde_json::to_writer(
        io::BufWriter::new(fs::File::create(final_path.clone()).unwrap()),
        &raw,
    )
    .unwrap();

    (raw, final_path)
}

#[derive(Debug)]
pub enum DataError {
    NoFile,
    BadFile(path::PathBuf, serde_json::Error),
    Other(path::PathBuf, io::Error),
}

pub fn maybe_get_existing_raw_data<T: DeserializeOwned>(
    json_db_path: &PathBuf,
) -> Result<T, DataError> {
    let maybe_raw: Result<T, DataError> = match fs::File::open(json_db_path.clone()) {
        Ok(reader) => {
            match serde_json::from_reader(io::BufReader::with_capacity(8388608, reader)) {
                Ok(tracker) => Ok(tracker),
                Err(e) => {
                    println!(
                        "could not deserialize data from path: {:?}",
                        json_db_path.display()
                    );
                    Err(DataError::BadFile(json_db_path.clone(), e))
                }
            }
        }
        Err(e) => match e.kind() {
            io::ErrorKind::NotFound => Err(DataError::NoFile),
            _ => {
                println!("could not load file: {:?}", json_db_path.display());
                Err(DataError::Other(json_db_path.clone(), e))
            }
        },
    };

    maybe_raw
}

pub fn bootstrap_raw_data<T: Default + DeserializeOwned + Serialize, S: Into<String>>(
    app_data_path: &PathBuf,
    child_list: Vec<S>,
) -> (T, PathBuf) {
    let json_db_path = localfs::build_tree_for_file(app_data_path, child_list);

    let maybe_raw = maybe_get_existing_raw_data(&json_db_path);

    let raw = match maybe_raw {
        Err(DataError::NoFile) => {
            let empty = T::default();
            serde_json::to_writer(
                io::BufWriter::new(fs::File::create(json_db_path.clone()).unwrap()),
                &empty,
            )
            .unwrap();
            empty
        }
        Err(e) => {
            panic!(
                "could not load existing file for some reason, being safe and aborting, {:?}",
                e
            )
        }
        Ok(x) => x,
    };

    (raw, json_db_path)
}

pub struct FileAllower {
    allowed_set: Option<BTreeSet<PathBuf>>,
}

impl FileAllower {
    pub fn new(maybe_allow_list: &Option<Vec<PathBuf>>) -> Self {
        FileAllower {
            allowed_set: match maybe_allow_list {
                Some(allow_list) => Some(allow_list.iter().cloned().collect()),
                None => None,
            },
        }
    }

    pub fn is_allowed(&self, filename: &PathBuf) -> bool {
        match self.allowed_set {
            Some(ref v) => v.contains(filename),
            None => true,
        }
    }
}
