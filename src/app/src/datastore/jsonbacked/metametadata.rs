use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use musiqcore::datastore::jsonbacked::common;
use musiqcore::datastore::localfs;

pub struct MetadataLibrary {
    pub composite_artists: BTreeMap<musiqlibrary::ID, Vec<String>>,
}

impl MetadataLibrary {
    pub fn new(app_data_path: &PathBuf) -> Self {
        let json_db_path =
            localfs::build_tree_for_file(app_data_path, vec!["data", "metadata", "metadata.json"]);

        let raw = match common::maybe_get_existing_raw_data(&json_db_path) {
            Ok(v) => v,
            Err(common::DataError::NoFile) => RawMetaMetadata {
                composite_artists: BTreeMap::new(),
            },
            Err(e) => panic!("unexpected error trying to load playlist data: {:?}", e),
        };

        let composite_artists = raw.into_canon();

        MetadataLibrary { composite_artists }
    }

    pub fn try_expand_artist(&self, id: &musiqlibrary::ID) -> Option<&Vec<String>> {
        self.composite_artists.get(id)
    }
}

#[derive(Deserialize, Serialize, Default)]
struct RawMetaMetadata {
    composite_artists: BTreeMap<String, Vec<String>>,
}

impl RawMetaMetadata {
    fn into_canon(self) -> BTreeMap<musiqlibrary::ID, Vec<String>> {
        self.composite_artists
            .into_iter()
            .map(|(k, v)| (musiqlibrary::ID::new(&k), v))
            .collect()
    }
}
