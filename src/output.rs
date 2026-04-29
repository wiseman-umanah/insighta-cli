use serde::Deserialize;
use tabled::{Table, Tabled};

#[derive(Debug, Deserialize, Tabled)]
pub struct ProfileRow {
    pub id: String,
    pub name: String,
    pub gender: String,
    pub age: i32,
    pub age_group: String,
    pub country_id: String,
    pub country_name: String,
    pub gender_probability: f64,
    pub created_at: String,
}

pub fn print_profiles(rows: Vec<ProfileRow>) {
    println!("{}", Table::new(rows));
}
