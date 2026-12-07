use std::{fs::{create_dir_all}, result::Result::Ok, vec};
use crossterm::event::{self, Event, KeyCode::{self}, KeyModifiers};
use ratatui::{DefaultTerminal, Frame, style::Style, widgets::{Paragraph, TableState}};
use ratatui_textarea::TextArea;
use rusqlite::{Connection};
use crate::{components::{new_screen::{components::{new_screen_helpers, note_textarea_style, title_textarea_style}, events::{add_note_event, go_back_event}, screen::note_screen_layout}, notes_screen::{components::{notes_list_table, notes_screen_help}, events::{delete_note_event, view_note_event}}, read_screen::{components::{read_note_paragraph, read_screen_help, read_title_paragraph}, events::{back_event, redirect_to_edit_screen}, screen::read_screen_layout}, update_screen::{components::update_screen_help, events::{redirect_to_read_screen, save_note_event, update_note_event}, screen::update_screen_layout}}, database::{actions::{create_table,read_all_note}, schema::Note}, states::state::{App, Focus, Screens}};



mod  database;
mod states;
pub mod components;





impl App {


    fn new()->Self{

        let mut notetextarea = TextArea::default();
        let mut titletextarea = TextArea::default();
        
        let mut table_state = TableState::default();


        let focus_state = Focus::NoteFocus;
        let table_content = Vec::<Note>::new();

        let screen_state = Screens::NotesScreen;

        let current_title = "".to_string();
        let current_note  ="".to_string();

        let title_scroll_offset = (0,0);
        let note_scroll_offset = (0,0);


        notetextarea.set_wrap_mode(ratatui_textarea::WrapMode::WordOrGlyph);
        notetextarea.set_cursor_line_style(Style::default());



        titletextarea.set_wrap_mode(ratatui_textarea::WrapMode::WordOrGlyph);
        titletextarea.set_cursor_line_style(Style::default());
        

        table_state.select(Some(0));



        Self{notetextarea,titletextarea,current_title
            ,current_note,focus_state,table_state
            ,table_content,screen_state
            ,title_scroll_offset,note_scroll_offset
        }

    }


    fn app(&mut self,terminal: &mut DefaultTerminal) -> color_eyre::Result<()>{

        let path =  match dirs::data_local_dir() {
            Some(base_path) =>{
                let app_dir = base_path.join("nucleo");
                create_dir_all(&app_dir)?;
                app_dir.join("note.db")
            },
            None =>{
                return Ok(());
            }
        };
            
        let connection = Connection::open(path)?;
        create_table(&connection)?;

        match read_all_note(&connection) {
            Ok(result) =>{
                self.table_content = result;
            }
            Err(error)=>{
                return  Err(error.into());
            }
        };
        

        loop {
                terminal.draw(|frame|{self.render(frame)})?;
                if let Event::Key(key) = event::read()?{
                

                match key.code {
                    


                        event::KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL)=>{

                            self.screen_state = Screens::NewScreen;
                            self.focus_state = Focus::TitleFocus;

                            self.titletextarea.select_all();
                            self.titletextarea.cut();
                            self.titletextarea.insert_str("");


                            self.notetextarea.select_all();
                            self.notetextarea.cut();
                            self.notetextarea.insert_str("");

                        }

                        event::KeyCode::Esc=>{
                            return  Ok(());
                        },


                        _ => {}

                }




                match self.screen_state {
                    
                    Screens::NotesScreen =>{



                        match key.code{
                            

                            KeyCode::Up=>{

                                self.table_state.select_previous();
                            }

                            KeyCode::Down=>{

                                self.table_state.select_next();

                            }

                            KeyCode::Enter=>{
                                view_note_event(self);
                            }


                            KeyCode::Delete=>{
                                delete_note_event(self, &connection);
                            },

                            _ =>{}

                                
                        }

                          
                        

                    },
                    Screens::ReadScreen =>{


                        match  key.code {
                            
                            event::KeyCode::Char('b') if key.modifiers.contains(KeyModifiers::CONTROL)=>{
                                back_event(self);
                            },

                            event::KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL)=>{

                                redirect_to_edit_screen(self);

                            },

                            event::KeyCode::Char('t') if key.modifiers.contains(KeyModifiers::CONTROL)=>{


                                    self.focus_state.set_edit_focus();
                                    continue;

                            },

                            _ => {}
                            
                        }




                        match self.focus_state {
                            
                            Focus::TitleFocus=>{
                                
                                if key.code == KeyCode::Left{
                                    
                                    self.title_scroll_offset.1 = self.title_scroll_offset.1.saturating_sub(1);
                                    
                                }else if key.code == KeyCode::Right{

                                   self.title_scroll_offset.1 = self.title_scroll_offset.1.saturating_add(1);

                                }
                            },
                            Focus::NoteFocus=>{

                                if key.code == KeyCode::Up{

                                    self.note_scroll_offset.0 = self.note_scroll_offset.0.saturating_sub(1);
                                    
                                }else if key.code == KeyCode::Down{

                                    self.note_scroll_offset.0 = self.note_scroll_offset.0.saturating_add(1);

                                }else if key.code == KeyCode::Left{

                                    self.note_scroll_offset.1 = self.note_scroll_offset.1.saturating_sub(1);

                                }else if key.code == KeyCode::Right{

                                    self.note_scroll_offset.1 = self.note_scroll_offset.1.saturating_add(1);
                                }

                            },
                            
                            _ =>{}
                    
                        }

                    },
                    Screens::NewScreen =>{



                        match key.code {

                            event::KeyCode::Char('b') if key.modifiers.contains(KeyModifiers::CONTROL)=>{
                                go_back_event(self);
                            },
                            
                            event::KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL)=>{
                                    
                                add_note_event(self, &connection);
                            },

                            event::KeyCode::Char('t') if key.modifiers.contains(KeyModifiers::CONTROL)=>{

                                self.focus_state.set_edit_focus();
                                continue;

                            },

                            _ =>{}

                        }


                        match self.focus_state {
                            
                            Focus::TitleFocus=>{
                                
                                if key.code != KeyCode::Enter {
                                    self.titletextarea.input(key);
                                }
                            },
                            Focus::NoteFocus=>{
                                self.notetextarea.input(key);
                            },
                            
                            _ =>{}
                    
                        }
                        
                    },
                    Screens::UpdateScreen =>{



                        match key.code {
                            


                            event::KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL)=>{


                                update_note_event(self, &connection);

                            },


                            event::KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL)=>{
                                    

                                save_note_event(self, &connection);

                                                
                            },

                            event::KeyCode::Char('b') if key.modifiers.contains(KeyModifiers::CONTROL)=>{
                                
                                redirect_to_read_screen(self);
                            },

                            event::KeyCode::Char('t') if key.modifiers.contains(KeyModifiers::CONTROL)=>{

                                    self.focus_state.set_edit_focus();
                                    continue;
                            
                            },

                            _ =>{}

                        }



                        match self.focus_state {
                            
                            Focus::TitleFocus=>{
                                
                                if key.code != KeyCode::Enter {
                                    self.titletextarea.input(key);
                                }
                            },
                            Focus::NoteFocus=>{
                                self.notetextarea.input(key);
                            },
                            
                            _ =>{}
                            
                        }

                    }
                
                }
        
            }
        }

    }


    fn render(&mut self,frame: &mut Frame) {


        self.notetextarea.set_block(note_textarea_style(self.focus_state));
        self.titletextarea.set_block(title_textarea_style(self.focus_state));

        let read_note_para = read_note_paragraph(self.focus_state,self.note_scroll_offset,self.current_note.clone());
        let read_title_para = read_title_paragraph(self.focus_state,self.title_scroll_offset,self.current_title.clone());


        let note_table =notes_list_table(self.table_content.clone());
        
        let notes_screen = note_screen_layout(frame);
        let edit_screen = update_screen_layout(frame);
        let read_screen = read_screen_layout(frame);

        let new_entry_help =vec!["New Save : Ctrl + X","Back : Ctrl + B","Focus Change : Ctrl + T"];
        let note_help =vec!["New : Ctrl + N","View : Enter",];
        let read_help =vec!["Back : Ctrl + B","Update : Ctrl + E","Focus Change : Ctrl + T","Scrolling : Arrow Keys"];
        let update_help =vec!["New Save : Ctrl + X","Back : Ctrl + B","Update : Ctrl + R","Focus Change : Ctrl + T"];

       
        let new_screen_help =new_screen_helpers(edit_screen[2],new_entry_help.clone());
        let note_screen_help = notes_screen_help(notes_screen[2],note_help.clone());
        let update_screen_help = update_screen_help(edit_screen[2],update_help.clone());
        let read_screen_help =read_screen_help(read_screen[2],read_help.clone());




        if self.screen_state == Screens::NotesScreen {

            self.focus_state = Focus::ListFocus;
            frame.render_stateful_widget(note_table,notes_screen[1],&mut self.table_state);
            
            for(i,help) in note_help.iter().enumerate(){
                frame.render_widget(Paragraph::new(*help), note_screen_help[i]);
            }
            
        }



        if self.screen_state == Screens::ReadScreen{

            frame.render_widget(read_title_para, read_screen[0]);
            frame.render_widget(read_note_para, read_screen[1]);



            for(i,help) in read_help.iter().enumerate(){
                frame.render_widget(Paragraph::new(*help), read_screen_help[i]);
            }
        }


        if  self.screen_state == Screens::NewScreen  {

            frame.render_widget(&self.titletextarea, edit_screen[0]);
            frame.render_widget(&self.notetextarea, edit_screen[1]);

            for(i,help) in new_entry_help.iter().enumerate(){
                frame.render_widget(Paragraph::new(*help), new_screen_help[i]);
            }
            
        }

        if self.screen_state == Screens::UpdateScreen{
            
            frame.render_widget(&self.titletextarea, edit_screen[0]);
            frame.render_widget(&self.notetextarea, edit_screen[1]);

            for(i,help) in update_help.iter().enumerate(){
                frame.render_widget(Paragraph::new(*help), update_screen_help[i]);
            }

        }

        

    }

    
}




fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    

    ratatui::run(|terminal| -> color_eyre::Result<()>{
        let mut app = App::new();
        app.app(terminal)?;
        Ok(())   
    })?;
    
    Ok(())
}
