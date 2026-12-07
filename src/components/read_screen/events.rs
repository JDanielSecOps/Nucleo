use crate::states::state::{App, Focus, Screens};





pub fn back_event(app: &mut App){


    app.screen_state = Screens::NotesScreen;
    app.focus_state = Focus::NoteFocus;

    app.title_scroll_offset = (0,0);
    app.note_scroll_offset = (0,0);

    
}


pub fn redirect_to_edit_screen(app : &mut App){


        match app.table_state.selected(){
        Some(i) =>{
            match app.table_content.get(i){
                Some(note) =>{
                    app.titletextarea.select_all();
                    app.titletextarea.cut();
                    app.titletextarea.insert_str(&note.title);


                    app.notetextarea.select_all();
                    app.notetextarea.cut();
                    app.notetextarea.insert_str(&note.note);
                }
                None =>{}
            } 
        },
        None =>{}
    }

    app.screen_state = Screens::UpdateScreen;
    app.focus_state = Focus::TitleFocus;
}