use chrono::{DateTime, Utc};
use uuid::Uuid;



#[derive(Debug,Clone)]
pub struct Note{

    pub id : Uuid,
    pub created_on:DateTime<Utc>, 
    pub note : String,
    pub title : String
}




