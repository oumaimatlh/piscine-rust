use std::cell::RefCell;
use std::rc::Rc;
pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    pub value: Rc<RefCell<usize>>,
    pub max: usize, 
}


impl Tracker {
    pub fn new(max: usize ) -> Self {
        Self{
            messages:RefCell::new(vec![]),
            value:Rc::new(RefCell::new(0 as usize)),
            max
        }
    }

    pub fn set_value(&self, value: &Rc<usize>) {
        let count = Rc::strong_count(value);

        if count > self.max {
            self.messages.borrow_mut().push(
                "Error: You can't go over your quota!".to_string()
            );
            return;
        }

        let pct = (count * 100) / self.max;

        if pct > 70 {
            self.messages.borrow_mut().push(format!(
                "Warning: You have used up over {}% of your quota!",
                pct
            ));
    }

    *self.value.borrow_mut() = count;
}

pub fn peek(&self, value: &Rc<usize>) {
    let count = Rc::strong_count(value);
    let pct = (count * 100) / self.max;

    self.messages.borrow_mut().push(format!(
        "Info: This value would use {}% of your quota",
        pct
    ));
}
}




/*
    default d borrowing : 
        & => plusieurs 
        &mut => une seule qui est autorisée sans aucune reference est activée

        let x = Strin....
        let x1 = &mut x;
        let x2 = &x => Error ;
        
    RefCell => Autorise ce comportement d modification d apres reference 
    let x = 10;
    x = 20 //Error missing mut ;

    => RefCell permet d Verifier rules of borrowing pendant execution et noon compile time

    let x = RefCell::new(10)
    *x.borrow_mut() = 20 //donner un acces mutable 
    x.borrow() //Donner un acces immuable Ref<T>


    Pourquooi on utiliser *x : 
        x.borrow_mut() => RefMut<T>  Smart Pointer qui donne acces a la valuur stocker ds RefCell 
        *r permet acceder a cette valeur pour le modifier 
        RefCell est une structure qui contient principalement deux choses :
             Un compteur qui suit les borrowings actifs.
             value 

*/