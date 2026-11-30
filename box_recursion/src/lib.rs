
#[derive(Debug, PartialEq, Clone)]
pub enum Role {
    CEO,
    Manager,
    Worker,
}

impl From<&str> for Role {
    fn from(s: &str) -> Role {
        if s == "CEO" {
            Role::CEO
        } else if s == "Manager" {
            Role::Manager
        } else {
            Role::Worker
        }
    }
}

#[derive(Debug)]
pub struct WorkEnvironment {
    pub grade: Link,
}

pub type Link = Option<Box<Worker>>;

#[derive(Debug)]
pub struct Worker {
    pub role: Role,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> Self {
        Self { grade: None }
    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        let old_list = self.grade.take();

        let worker = Worker {
            role: Role::from(role),
            name: name.to_string(),
            next: old_list,
        };

        self.grade = Some(Box::new(worker));
    }

    pub fn remove_worker(&mut self) -> Option<String> {
        let mut worker = self.grade.take()?;

        self.grade = worker.next.take();

        Some(worker.name)
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        let worker = self.grade.as_ref()?;

        Some((worker.name.clone(), worker.role.clone()))
    }
}
