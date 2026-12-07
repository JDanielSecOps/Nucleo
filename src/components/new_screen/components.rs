use std::rc::Rc;

use ratatui::{layout::{Constraint, Direction, Flex::SpaceAround, Layout, Rect}, style::Style, widgets::{Block, BorderType, Padding}};
use crate::states::state::Focus;








pub fn note_textarea_style(focus_state : Focus) -> Block<'static>{


    let note_textarea_style = if focus_state == Focus::NoteFocus {

        Style::new().light_blue()

    }else {

        Style::new()

    };

    let note_textarea_block =Block::bordered().title("Note").padding(Padding::new(1, 1,1, 1))
    .border_style(note_textarea_style).border_type(BorderType::Rounded);

    return  note_textarea_block;

}

pub fn title_textarea_style(focus_state : Focus)-> Block<'static>{

    let title_textarea_style = if focus_state == Focus::TitleFocus {

        Style::new().light_blue()

    }else {

        Style::new()

    };


   let title_textarea_block = Block::bordered().title("Title").padding(Padding::new(1, 1,1, 1))
    .border_style(title_textarea_style).border_type(BorderType::Rounded);

    return title_textarea_block;

}

pub fn new_screen_helpers(new_screen_help_area : Rect,new_entry_help : Vec<&str>) -> Rc<[Rect]> {

    


    let note_screen_help_constraints : Vec<Constraint>=new_entry_help.iter()
    .map(|item| Constraint::Length(item.len() as u16)).collect();

    let new_screen_help = Layout::default()
        .direction(Direction::Horizontal)
        .flex(SpaceAround)
        .constraints(note_screen_help_constraints)
        .split(new_screen_help_area);

    return new_screen_help; 
}





