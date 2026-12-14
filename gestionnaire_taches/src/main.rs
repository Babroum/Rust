mod tache;
use tache::Tache;

use std::env::args;
use std::process::exit;
use std::fs;
use std::io::ErrorKind;

enum Commande{
    Add(String),
    List,
    Done(usize),
    Remove(usize)
}

fn parser_numero(reste: &[String]) -> Result<usize, String>{
    match reste{
        // récupère le premier élément et ignore le reste
        [el, ..] => {
            // essaye de transformer en usize 
            match el.parse::<usize>(){
                Ok(r) if r == 0 => Err("Problème : Indice 0 impossible".to_string()),
                Ok(r) => Ok(r),
                Err(e) => Err(format!("Problème : conversion en usize impossible (done) {e}"))
            }
        },
        [] => Err("Problème : Aucun indice".to_string())
    }
}

fn parser_commande(args: &[String]) -> Result<Commande, String>{
    match args{
        [_, commande, reste @ ..] => {
            match commande.as_str() {
                "add"    => {
                    let texte = reste.join(" ");
                    if texte.is_empty() {return Err("Problème : Aucune tâche à ajouter".to_string())}
                    Ok(Commande::Add(texte.to_string()))
                },
                "list"   => Ok(Commande::List),
                "done"   => Ok(Commande::Done(parser_numero(reste)?)),
                "remove" => Ok(Commande::Remove(parser_numero(reste)?)),
                _ => Err(format!("Problème : Commande inconnue, {}", commande.as_str()).to_string())
            }
        },
        _ => Err("Problème : Aucun argument".to_string()) 
    } 
}

fn lire_json() -> Result<Vec<Tache>, Box<dyn std::error::Error>>{
    let texte = match fs::read_to_string("taches.json") {
        Ok(contenu) if !contenu.trim().is_empty() => contenu,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("Problème : Lecture du json impossible, {}", e).into()),
        Ok(_) => return Ok(Vec::new())
    };

    let taches = serde_json::from_str::<Vec<Tache>>(&texte)?;
    Ok(taches)
}

fn ecrire_json(taches: &[Tache]) -> Result<(), Box<dyn std::error::Error>>{
    let texte: String = serde_json::to_string_pretty(taches)?;
    Ok(fs::write("taches.json", texte)?)
}

fn run() -> Result<(), Box<dyn std::error::Error>>{
    let commande: Commande = parser_commande(args().collect::<Vec<String>>().as_slice())?;
    
    match commande{
        Commande::Add(valeur) => {
            let mut json: Vec<Tache> = lire_json()?;
            let tache: Tache = Tache::new(valeur);
            json.push(tache);
            ecrire_json(&json)?;
        },
        Commande::List => {
            let json: Vec<Tache> = lire_json()?;
            for (i, tache) in json.iter().enumerate(){
                if tache.get_terminee(){
                    println!("{}. [x] {}", i+1, tache.get_texte());
                }else{
                    println!("{}. [ ] {}", i+1, tache.get_texte());
                }
            }
        },
        Commande::Done(indice) => {
            let mut json: Vec<Tache> = lire_json()?;
            if indice-1 < json.len(){
                json[indice-1].terminer();
            }else{
                return Err(format!("Problème : L'élément à l'indice {} n'existe pas (done)", indice).into());
            }
            ecrire_json(&json)?;

        },
        Commande::Remove(indice) => {
            let mut json: Vec<Tache> = lire_json()?;
            if indice-1 < json.len(){
                json.remove(indice-1);
            }else{
                return Err(format!("Problème : L'élément à l'indice {} n'existe pas (remove)", indice).into());
            }
            ecrire_json(&json)?;
        }
    }

    Ok(())
}

fn main(){
    if let Err(e) = run(){
        eprintln!("{}", e);
        exit(1);
    }

    // Questions : 
    // 1 &self c'est pour le mode lecture, &mut self c'est pour la modification et self, c'est un
    //   consommable ducoup l'objet est donné a la méthode et n'existe que dans celle ci, l'objet
    //   appelant est déplacé dans la méthode et n'est plus utilisable. 
    // 2 sans bras pour une variante Rust ne sait pas quoi faire, Rust force à décidé avant la
    //   compilation.
    // 3 #[derive(Serialize, Deserialize)] macro de conversion qui génère le code pour la struct.
}
