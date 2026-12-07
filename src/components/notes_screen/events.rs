use rusqlite::Connection;

use crate::{database::actions::{delete_note, read_all_note}, states::state::{App, Focus, Screens}};









pub fn view_note_event( app : &mut App){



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
        app.focus_state = Focus::TitleFocus;


}




pub fn delete_note_event(app : &mut App, connection : &Connection){


        match app.table_state.selected(){
            
            Some(i) =>{
                match app.table_content.get(i){
                    Some(note) =>{
                        match delete_note(&connection, note.id){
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