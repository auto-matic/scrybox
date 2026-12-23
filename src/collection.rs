use std::fs;

use crate::{config::Config, db::ScryboxDB};
use anyhow::Result;
use csv::Reader;
use rayon::prelude::*;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CollectionCard {
    binder_name: String,
    binder_type: String,
    quantity: i32,
    scryfall_id: String,
}

#[derive(Debug)]
pub struct Collection {
    cards: Vec<CollectionCard>,
}

impl Collection {
    pub fn size(&self) -> usize {
        self.cards.len()
    }
    pub fn load_collection(config: &Config) -> Result<Collection> {
        let collection_str = fs::read_to_string(&config.files.collection)?
            .replace("Binder Name", "binder_name")
            .replace("Binder Type", "binder_type")
            .replace("Quantity", "quantity")
            .replace("Scryfall ID", "scryfall_id");
        let mut rdr = Reader::from_reader(collection_str.as_bytes());
        Ok(Collection {
            cards: rdr
                .deserialize()
                .par_bridge()
                .filter_map(|r| r.ok())
                .collect(),
        })
    }

    pub fn insert_collection(&self, db: &mut ScryboxDB) -> Result<()> {
        let tx = db.connection.transaction()?;
        {
            let mut stmt = tx.prepare("INSERT INTO collection_card (binder_name, binder_type, quantity, scryfall_id, collection_id) VALUES (?1, ?2, ?3, ?4, ?5)")?;
            for (i, c) in self.cards.iter().enumerate() {
                stmt.execute((
                    &c.binder_name,
                    &c.binder_type,
                    &c.quantity,
                    &c.scryfall_id,
                    i as i32,
                ))?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}
