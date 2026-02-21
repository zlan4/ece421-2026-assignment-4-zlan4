use self::LinkedList::*;
use im::list::*;

#[derive(Debug, PartialEq)]

pub enum LinkedList<T>{
    Tail,
    Head(List<T>),
}

impl<T> LinkedList<T>{
    // Add your code here.
    pub fn empty()->Self {
		LinkedList::Tail
	}
	pub fn new(t:T)->Self {
		LinkedList::Head(cons(t, List::new()))
	}
	pub fn push(self, t:T)->Self {
        match self {
            LinkedList::Tail => LinkedList::Head(cons(t, List::new())),
            LinkedList::Head(list) => LinkedList::Head(cons(t, list)),
        }
	}
	pub fn push_back(&mut self, t:T) {
		match self {
            LinkedList::Tail => {
                *self = LinkedList::Head(cons(t, List::new()));
            } LinkedList::Head(list) => {
                let mut new_list = list.clone();
                new_list = new_list.push_back(t);
                *self = LinkedList::Head(new_list);
            }
        }
	}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn it_works(){
        let mut l = LinkedList::new(3);
        l = l.push(4);
        assert_eq!(l,Head(cons(4, cons(3, List::new()))));
        l.push_back(2);
        assert_eq!(l,Head(cons(4, cons(3, cons(2,
            List::new())))));
        }
    }

fn main() {

}