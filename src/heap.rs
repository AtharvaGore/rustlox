use std::num::IntErrorKind;

#[derive(Debug)]
pub enum Object{
    string(String)
}

#[derive(Debug)]
pub struct Heap{
    slots: Vec<(u32,bool,Option<Object>)>,
    freelist: Vec<usize>
}

#[derive(Debug,Clone)]
pub struct Handle{
    index: usize,
    generation: u32
}

impl Heap{

    fn free(&mut self,index: usize){
        
        self.freelist.push(index);
        self.slots[index].2 = None;
        self.slots[index].0+=1;
    }

    pub fn marksweep(&mut self,roots: Vec<&Handle>){

        // prepare for marksweep
        for index in 0..self.slots.len(){
            self.slots[index].1 = false;
        }
        // marking
        for handle in roots{
            if handle.index>=self.slots.len(){
                continue;
            }
            if handle.generation!=self.slots[handle.index].0{
                self.slots[handle.index].1 = self.slots[handle.index].1 || false;
            }
            else{
                self.slots[handle.index].1 = self.slots[handle.index].1 || true;
            }
        }
        // sweep
        for index in 0..self.slots.len(){
            match self.slots[index].2{
                None => {continue;},
                _ => ()
            }
            if !self.slots[index].1{
                self.free(index);
            }
        }

    }
    pub fn alloc(&mut self,obj: Object) -> Handle{
        let mut index = self.slots.len();
        if self.freelist.len()>=1{
            index = self.freelist[0];
            self.freelist.remove(0);
            self.slots[index] = (self.slots[index].0,false,Some(obj));
        }
        else {
            self.slots.push((1,false,Some(obj)))
        }
        let temp = Handle{
            index:index,
            generation:self.slots[index].0
        };
        return temp
    }

    pub fn get(&mut self,handle: Handle) -> &Option<Object>{
        let index = handle.index;
        if self.slots[index].0==handle.generation{
            &self.slots[index].2
        }
        else{
            &None
        }
    }

    pub fn new() -> Self{
        Self{
            slots: Vec::new(),
            freelist: vec![]
        }

    }
}