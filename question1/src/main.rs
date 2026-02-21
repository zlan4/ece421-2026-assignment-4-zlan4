use self::LinkedList::*;

#[derive(Debug, PartialEq)]

pub enum LinkedList<T>{
	Tail,
	Head(T,Box<LinkedList<T>>),
}

impl<T> LinkedList<T>{
	//add your code here:
	pub fn empty()->Self {
		LinkedList::Tail
	}
	pub fn new(t:T)->Self {
		LinkedList::Head(t, Box::new(LinkedList::Tail))
	}
	pub fn push(self, t:T)->Self {
		LinkedList::Head(t, Box::new(self))
	}
	pub fn push_back(&mut self, t:T) {
		match self {
            LinkedList::Tail => {
				*self = LinkedList::Head(t, Box::new(LinkedList::Tail));
            } LinkedList::Head(_, next_node) => {
                next_node.push_back(t);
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
		l= l.push(4);
		assert_eq!(l,Head(4,Box::new(Head(3,Box::new(Tail)))));

		l.push_back(2);
		assert_eq!(l,Head(4,Box::new(Head(3,Box::new(Head(2,Box::new(Tail)))))));
	}
}

fn main(){
	
}