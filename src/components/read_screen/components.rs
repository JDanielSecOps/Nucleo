use std::rc::Rc;

use ratatui::{layout::{Constraint, Direction, Flex::SpaceAround, Layout, Rect}, style::Style, widgets::{Block, BorderType, Borders, Padding, Paragraph}};

use crate::states::state::{Focus::{self, NoteFocus, TitleFocus}};







pub fn read_note_paragraph(focus_state : Focus , note_scroll_offset :(u16, u16),current_note : String) -> Paragraph<'static> {

    let note_block_style = if focus_state == NoteFocus {
        Style::new().light_blue()
    }else {
        Style::new()
    };

    let read_note = Block::default().borders(Borders::ALL)
        .border_type(BorderType::Rounded).title("Note")
        .padding(Padding::new(1, 1, 1, 1))
        .border_style(note_block_style);



    let read_note_paragraph = Paragraph::new(current_note)
        .block(read_note).scroll(note_scroll_offset);

    return read_note_paragraph
}



pub fn read_title_paragraph(focus_state : Focus , title_scroll_offset :(u16, u16),current_title : String) -> Paragraph<'static> {


    let title_block_style = if focus_state == TitleFocus {
        Style::new().light_blue()
    }else {
        Style::new()
    };


    let read_title = Block::bordered().border_type(BorderType::Rounded).title("Title")
    .padding(Padding::new(1, 1, 1, 1))
    .border_style(title_block_style);

    let read_title_paragraph=Paragraph::new(current_title)
        .block(read_title).scroll(title_scroll_offset);


    return read_title_paragraph
}




pub fn read_screen_help(read_screen_help_area : Rect,read_help : Vec<&str>)-> Rc<[Rect]> {

    

    let read_screen_help_constraints : Vec<Constraint>=read_help.iter()
        .map(|item| Constraint::Length(item.len() as u16)).collect();


    let read_screen_help = Layout::default()
        .direction(Direction::Horizontal)
        .flex(SpaceAround)
        .constraints(read_screen_help_constraints)
        .split(read_screen_help_area);

    return  read_screen_help;
    
}