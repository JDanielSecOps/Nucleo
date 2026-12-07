use ratatui::widgets::TableState;
use ratatui_textarea::TextArea;

use crate::database::schema::Note;





#[derive(Clone, Copy,PartialEq)]
pub enum Focus{

    TitleFocus,
    NoteFocus,
    ListFocus,

}

#[derive(PartialEq)]
pub enum Screens{
    
    NotesScreen,
    ReadScreen,
    NewScreen,
    UpdateScreen
}
impl Focus  {
    
    pub fn next(&self)-> Self{

        match self {
            Focus::TitleFocus => Focus::NoteFocus,
            Focus::NoteFocus => Focus::TitleFocus,
            _ => Focus::TitleFocus
        }

    }



    pub fn set_edit_focus(&mut self){
        *self = self.next();
    }
}





pub struct App{

    pub(crate) notetextarea : TextArea<'static>,
    pub(crate) titletextarea: TextArea<'static>,
    pub(crate) current_title : String,
    pub(crate) current_note : String,
    pub(crate) focus_state : Focus,
    pub(crate) table_state : TableState,
    pub(crate) table_content : Vec<Note>,
    pub(crate) screen_state : Screens,
    pub(crate) note_scroll_offset : (u16,u16),
    pub(crate) title_scroll_offset : (u16,u16),
    
}

#[allow(dead_code)]
impl Screens {
    
    pub fn next(&self) -> Self{
        
        match self {
            Screens::NotesScreen => Screens::ReadScreen,
            Screens::ReadScreen => Screens::NotesScreen,
            _ => Screens::ReadScreen
        }
    }

    pub fn circulate(&mut self){
        *self = self.next()
    }
}