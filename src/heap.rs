#[derive(Debug)]
pub enum Object{
    string(String)
}

#[derive(Debug)]
pub struct Heap{
    slots: Vec<(u8,Option<Object>)>,
    freelist: Vec<usize>
}

#[derive(Debug,Clone)]
pub struct Handle{
    index: usize,
    generation: u8
}

impl Heap{
    pub fn alloc(&mut self,obj: Object) -> Handle{
        let index = self.slots.len();
        self.slots.push((1,Some(obj)));
        let temp = Handle{
            index:index,
            generation:1
        };
        return temp
    }

    pub fn get(&mut self,handle: Handle) -> &Option<Object>{
        let index = handle.index;
        if self.slots[index].0==handle.generation{
            &self.slots[index].1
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