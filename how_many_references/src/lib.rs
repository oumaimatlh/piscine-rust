use std::rc::Rc;

pub struct Node {
    pub ref_list: Vec<Rc<String>>,
}

impl Node {
    pub fn new(ref_list: Vec<Rc<String>>) -> Self {
        Self {ref_list}
    }

    pub fn add_element(&mut self, element: Rc<String>) {
        self.ref_list.push(element)
    }

    pub fn rm_all_ref(&mut self, element: Rc<String>) {
        let mut  vec = vec![];
        for v in &self.ref_list {

            if Rc::ptr_eq(&element, v) {
                continue;
            }
            vec.push(v.clone());
        }
        self.ref_list = vec;
    }
}

pub fn how_many_references(ref_list: &Rc<String>) -> usize {
    Rc::strong_count(ref_list)
}


//Rc use reference count 
// Opération	Compteur
// Rc::new(value)	1
// Rc::clone(&a)	2
// Rc::clone(&a)	3
// Un owner disparaît	2
// Un autre owner disparaît	1
// Dernier owner disparaît

// si counnt == 0 => rust libere value 

/*

    Stack
a Rc pointer
b Rc pointer
    Heap — allocation Rc
Strong count: 2
Value: 10

*/