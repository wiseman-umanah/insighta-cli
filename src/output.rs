use serde::Deserialize;
use tabled::{Table, Tabled, settings::Style};

#[derive(Debug, Deserialize, Tabled)]
pub struct ProfileRow {
    #[tabled(rename = "ID")]
    pub id: String,
    #[tabled(rename = "Name")]
    pub name: String,
    #[tabled(rename = "Gender")]
    pub gender: String,
    #[tabled(rename = "Age")]
    pub age: i32,
    #[tabled(rename = "Age Group")]
    pub age_group: String,
    #[tabled(rename = "Country")]
    pub country_name: String,
    #[tabled(rename = "Gender Prob")]
    pub gender_probability: f64,
    #[tabled(rename = "Created")]
    pub created_at: String,
}

pub fn print_profiles(rows: Vec<ProfileRow>) {
    if rows.is_empty() {
        return;
    }
    
    let table = Table::new(&rows)
        .with(Style::modern())
        .to_string();
    
    println!("{}", table);
}
