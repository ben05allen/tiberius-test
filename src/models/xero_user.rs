use anyhow::Result;
use tiberius::Row;
// use uuid::Uuid;

#[derive(Debug)]
pub struct XeroUser {
    pub user_id: String,
    pub global_user_id: String,
    pub email_address: String,
    pub first_name: String,
    pub last_name: String,
    pub updated_date_utc: String,
    pub organisation_role: String,
}

impl XeroUser {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(XeroUser {
            user_id: row
                .get::<&str, _>("UserID")
                .expect("missing UserID")
                .to_string(),
            global_user_id: row
                .get::<&str, _>("GlobalUserID")
                .expect("missing GlobalUserID")
                .to_string(),
            email_address: row
                .get::<&str, _>("UserID")
                .expect("missing EmailAddress")
                .to_string(),
            first_name: row
                .get::<&str, _>("FirstName")
                .expect("missing FirstName")
                .to_string(),
            last_name: row
                .get::<&str, _>("LastName")
                .expect("missing LastName")
                .to_string(),
            updated_date_utc: row
                .get::<&str, _>("UpdatedDateUTC")
                .expect("missing UpdatedDateUTC")
                .to_string(),
            organisation_role: row
                .get::<&str, _>("OrganisationRole")
                .expect("missing OrganisationRole")
                .to_string(),
        })
    }
}
