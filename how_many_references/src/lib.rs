use std::rc::Rc;
#[derive(Clone)]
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
        let mut v = vec![];
        
        for i in 0..self.ref_list.len()  {
            if Rc::ptr_eq(&self.ref_list[i], &element){
                continue;
            }
            v.push(self.ref_list[i].clone());
        }
        self.ref_list = v;

    }
}

pub fn how_many_references(ref_list: &Rc<String>) -> usize {
    Rc::strong_count(ref_list)
}
