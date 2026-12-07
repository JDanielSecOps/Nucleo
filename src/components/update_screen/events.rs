use chrono::Utc;
use rusqlite::Connection;
use uuid::Uuid;

use crate::{database::{actions::{insert_note, read_all_note, update_note}, schema::Note}, states::state::{App, Focus, Screens}};








pub fn update_note_event(app : &mut App , connection : &Connection){


        match app.table_state.selected(){

            Some(i) =>{
                match app.table_content.get(i){
                    Some(note) =>{


                        let notes =Note{
                            id:note.id,
                            created_on:note.created_on,
                            note:app.notetextarea.lines().join("\n"),
                            title:app.titletextarea.lines().join("\n")
                        };


                        match update_note(&connection, notes){
                            Ok(_)=>{},
                            Err(_)=>{}
                        }
                    }
                    None =>{}
                } 
            },

            None =>{}

        }

        match read_all_note(&connection) {

            Ok(result) =>{
                app.table_content = result;
            }
            Err(_)=>{}

        };

}


pub fn save_note_event(app : &mut App , connection : &Connection){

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


pub fn redirect_to_read_screen(app : &mut App){


                                    
    app.title_scroll_offset = (0,0);
    app.note_scroll_offset = (0,0);

    match app.table_state.selected(){

        Some(i) =>{
            match app.table_content.get(i){
                Some(note) =>{
                    app.current_title = note.title.clone();
                    app.current_note = note.note.clone();
                }
                None =>{}
            } 
        },
        None =>{}

    }

    app.screen_state = Screens::ReadScreen;
    app.focus_state =Focus::TitleFocus;

}