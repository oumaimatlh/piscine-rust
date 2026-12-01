#[derive(Debug, PartialEq, Clone)]
pub enum Role {
    CEO,
    Manager,
    Worker,
}

impl From<&str> for Role {
    fn from(s : &str) -> Role {
        if s == "CEO" {
            Role::CEO
        }else if s == "Manager"{
            Role::Manager
        }else {
            Role::Worker
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorkEnvironment {
    pub grade: Link,
}

pub type Link = Option<Box<Worker>>;

#[derive(Debug, Clone)]
pub struct Worker {
    pub role: Role,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> Self {
        Self{grade:None}

    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        let worker = Worker {
            role: Role::from(role),
            name: name.to_string(),
            next: self.grade.take(), // On met take() pour prendre la valeur actuelle de grade et la remplacer par None, ce qui permet de lier le nouveau travailleur à l'ancien grade.
            // au contraire clone sert a copier a chaque fois worker ce qui entraine perte de performance et de memory 
        };
        self.grade = Some(Box::new(worker)); 

    }

    pub fn remove_worker(&mut self) -> Option<String> {
        let name = self.grade.clone().unwrap().name;
        self.grade = self.grade.clone().unwrap().next;
        Some(name) 
        /*  
            2- 2 eme methode
             let mut first = self.grade.take()?; //remplace self.grade par None !!
                self.grade = first.next.take();
                Some(first.name)
        
        */
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        Some((self.grade.clone().unwrap().name, self.grade.clone().unwrap().role))
    }
}


