use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Tache { texte: String, terminee: bool }

impl Tache{
    pub fn new(texte: String) -> Self{
        Self { texte, terminee: false }
    }

    pub fn terminer(&mut self){
        self.terminee = true
    }

    pub fn get_texte(&self) -> &str{
        &self.texte
    }

    pub fn get_terminee(&self) -> bool{
        self.terminee
    }
}
