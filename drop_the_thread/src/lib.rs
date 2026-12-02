use std::cell::{Cell, RefCell};
use std::ops::Drop;

#[derive(Debug)]
pub struct ThreadPool {
    pub drops: Cell<usize>,
    pub states: RefCell<Vec<bool>>
}

#[derive(Debug)]
pub struct Thread<'a>{
    pub pid:usize,
    pub cmd: String,
    pub parent: RefCell<&'a ThreadPool>,
}

impl ThreadPool {
    pub fn new() -> Self {
        Self{
            drops: Cell::new(0),
            states: RefCell::new(vec![]),
        }
    }

    pub fn new_thread(&self, c: String) -> (usize, Thread) {
        let thread = Thread {
            pid: self.states.borrow().len(),
            cmd:c,
            parent: RefCell::new(self)
        };
        self.states.borrow_mut().push(false);
        // println!("{:?}", &thread.parent);
        (thread.pid, thread)
        
    }   

    pub fn thread_len(&self) -> usize {
        // println!("{}", self.states.borrow().len());
        self.states.borrow().len()
        
    }

    pub fn is_dropped(&self, id: usize) -> bool {
        // println!("{}", self.states.borrow()[id]);
        self.states.borrow()[id]
    }

    pub fn drop_thread(&self, id: usize) {
        for i in 0..self.states.clone().borrow().len(){
            if i == id {
                if !self.states.clone().borrow()[i]{
                    self.states.borrow_mut()[i] = true;
                    self.drops.set(self.drops.get() + 1);
                }else {
                    panic!("{} is already dropped", id);
                }
            }
        }
        // println!("{:?}", self.states)
    }
}



impl<'a> Thread<'a> {
    pub fn new(p: usize, c: String, t: &'a ThreadPool) -> Self {
        Self {
            pid: p,
            cmd: c, 
            parent: RefCell::new(t)
        }
    }

    pub fn skill(self) {
        std::mem::drop(self)
    }
}
impl<'a> Drop for Thread<'a> {
    fn drop(&mut self) {
        self.parent.borrow().drop_thread(self.pid)
    }
}