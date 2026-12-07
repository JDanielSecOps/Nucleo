use chrono::Utc;
use rusqlite::Connection;
use uuid::Uuid;

use crate::{database::{actions::{insert_note, read_all_note}, schema::Note}, states::state::{App, Focus, Screens}};







pub fn go_back_event(app : &mut App){

    app.screen_state = Screens::NotesScreen;
    app.focus_state = Focus::NoteFocus;

    app.title_scroll_offset = (0,0);
    app.note_scroll_offset = (0,0);

}

pub fn add_note_event(app :&mut App , connection : &Connection){

        let notes =Note{
        id:Uuid::now_v7(),
        created_on: Utc::now(),
        note:app.notetextarea.lines().join("\n"),
        title:app.titletextarea.lines().join("\n")
    };
    
    let _ =insert_note(&connection, notes);


    match read_all_note(&connection) {
        Ok(result) =>{
            app.table_content = result;
        }
        Err(_)=>{}
    };
}