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

#[cfg(test)]
mod tests {
    use super::*;

    fn get_str<'a>(heap: &'a mut Heap, handle: &Handle) -> Option<&'a str> {
        match heap.get(handle.clone()) {
            Some(Object::string(s)) => Some(s.as_str()),
            None => None,
        }
    }

    #[test]
    fn new_heap_is_empty() {
        let heap = Heap::new();
        assert!(heap.slots.is_empty());
        assert!(heap.freelist.is_empty());
    }

    #[test]
    fn alloc_first_object_initializes_slot() {
        let mut heap = Heap::new();
        let h = heap.alloc(Object::string(String::from("hello")));

        assert_eq!(h.index, 0);
        assert_eq!(h.generation, 1);
        assert_eq!(heap.slots.len(), 1);
        assert!(!heap.slots[0].1);
        assert!(heap.freelist.is_empty());
        assert_eq!(get_str(&mut heap, &h), Some("hello"));
    }

    #[test]
    fn alloc_multiple_objects_assigns_sequential_indices() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));
        let c = heap.alloc(Object::string(String::from("c")));

        assert_eq!((a.index, a.generation), (0, 1));
        assert_eq!((b.index, b.generation), (1, 1));
        assert_eq!((c.index, c.generation), (2, 1));
        assert_eq!(heap.slots.len(), 3);
        assert_eq!(get_str(&mut heap, &a), Some("a"));
        assert_eq!(get_str(&mut heap, &b), Some("b"));
        assert_eq!(get_str(&mut heap, &c), Some("c"));
    }

    #[test]
    fn alloc_empty_and_unicode_strings() {
        let mut heap = Heap::new();
        let empty = heap.alloc(Object::string(String::new()));
        let multiline = heap.alloc(Object::string(String::from("line1\nline2")));
        let unicode = heap.alloc(Object::string(String::from("🦀 rust")));

        assert_eq!(get_str(&mut heap, &empty), Some(""));
        assert_eq!(get_str(&mut heap, &multiline), Some("line1\nline2"));
        assert_eq!(get_str(&mut heap, &unicode), Some("🦀 rust"));
    }

    #[test]
    fn get_with_wrong_future_generation_returns_none() {
        let mut heap = Heap::new();
        let h = heap.alloc(Object::string(String::from("hello")));
        let bogus = Handle {
            index: h.index,
            generation: h.generation + 1,
        };

        assert_eq!(get_str(&mut heap, &bogus), None);
        assert_eq!(get_str(&mut heap, &h), Some("hello"));
    }

    #[test]
    fn get_with_zero_generation_returns_none() {
        let mut heap = Heap::new();
        let h = heap.alloc(Object::string(String::from("hello")));
        let zero = Handle {
            index: h.index,
            generation: 0,
        };

        assert_eq!(get_str(&mut heap, &zero), None);
        assert_eq!(get_str(&mut heap, &h), Some("hello"));
    }

    #[test]
    fn free_clears_slot_bumps_generation_and_enqueues_index() {
        let mut heap = Heap::new();
        let h = heap.alloc(Object::string(String::from("hello")));

        heap.free(h.index);

        assert_eq!(heap.slots[0].0, 2);
        assert!(heap.slots[0].2.is_none());
        assert_eq!(heap.freelist, vec![0]);
        assert_eq!(get_str(&mut heap, &h), None);
    }

    #[test]
    fn alloc_reuses_freed_slot_with_bumped_generation() {
        let mut heap = Heap::new();
        let h1 = heap.alloc(Object::string(String::from("first")));
        heap.free(h1.index);

        let h2 = heap.alloc(Object::string(String::from("second")));

        assert_eq!((h2.index, h2.generation), (0, 2));
        assert_eq!(heap.slots.len(), 1);
        assert!(heap.freelist.is_empty());
        assert_eq!(get_str(&mut heap, &h2), Some("second"));
        assert_eq!(get_str(&mut heap, &h1), None);
    }

    #[test]
    fn freelist_reuses_slots_in_fifo_order() {
        let mut heap = Heap::new();
        let h0 = heap.alloc(Object::string(String::from("zero")));
        let h1 = heap.alloc(Object::string(String::from("one")));
        let h2 = heap.alloc(Object::string(String::from("two")));

        heap.free(h2.index);
        heap.free(h0.index);
        assert_eq!(heap.freelist, vec![2, 0]);

        let n1 = heap.alloc(Object::string(String::from("new_two")));
        let n2 = heap.alloc(Object::string(String::from("new_zero")));
        let n3 = heap.alloc(Object::string(String::from("three")));

        assert_eq!((n1.index, n1.generation), (2, 2));
        assert_eq!((n2.index, n2.generation), (0, 2));
        assert_eq!((n3.index, n3.generation), (3, 1));
        assert_eq!(heap.slots.len(), 4);
        assert!(heap.freelist.is_empty());
        assert_eq!(get_str(&mut heap, &n1), Some("new_two"));
        assert_eq!(get_str(&mut heap, &n2), Some("new_zero"));
        assert_eq!(get_str(&mut heap, &n3), Some("three"));
        assert_eq!(get_str(&mut heap, &h1), Some("one"));
        assert_eq!(get_str(&mut heap, &h0), None);
        assert_eq!(get_str(&mut heap, &h2), None);
    }

    #[test]
    fn repeated_free_and_reuse_increments_generation_each_time() {
        let mut heap = Heap::new();
        let mut old_handles = Vec::new();

        for expected_gen in 1..=5u32 {
            let expected = format!("v{expected_gen}");
            let h = heap.alloc(Object::string(expected.clone()));
            assert_eq!((h.index, h.generation), (0, expected_gen));
            assert_eq!(get_str(&mut heap, &h), Some(expected.as_str()));
            heap.free(h.index);
            old_handles.push(h);
        }

        let final_h = heap.alloc(Object::string(String::from("final")));
        assert_eq!((final_h.index, final_h.generation), (0, 6));
        assert_eq!(get_str(&mut heap, &final_h), Some("final"));

        for old in &old_handles {
            assert_eq!(get_str(&mut heap, old), None);
        }
    }

    #[test]
    fn marksweep_on_empty_heap_with_no_roots() {
        let mut heap = Heap::new();
        heap.marksweep(vec![]);

        assert!(heap.slots.is_empty());
        assert!(heap.freelist.is_empty());
    }

    #[test]
    fn marksweep_on_empty_heap_with_out_of_bounds_roots() {
        let mut heap = Heap::new();
        let r1 = Handle {
            index: 0,
            generation: 1,
        };
        let r2 = Handle {
            index: 99,
            generation: 1,
        };

        heap.marksweep(vec![&r1, &r2]);

        assert!(heap.slots.is_empty());
        assert!(heap.freelist.is_empty());
    }

    #[test]
    fn marksweep_keeps_all_rooted_objects() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));
        let c = heap.alloc(Object::string(String::from("c")));

        heap.marksweep(vec![&a, &b, &c]);

        assert!(heap.freelist.is_empty());
        for i in 0..3 {
            assert_eq!(heap.slots[i].0, 1);
            assert!(heap.slots[i].1);
        }
        assert_eq!(get_str(&mut heap, &a), Some("a"));
        assert_eq!(get_str(&mut heap, &b), Some("b"));
        assert_eq!(get_str(&mut heap, &c), Some("c"));
    }

    #[test]
    fn marksweep_frees_all_unrooted_objects() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));
        let c = heap.alloc(Object::string(String::from("c")));

        heap.marksweep(vec![]);

        assert_eq!(heap.freelist.len(), 3);
        for i in 0..3 {
            assert_eq!(heap.slots[i].0, 2);
            assert!(heap.slots[i].2.is_none());
        }
        assert_eq!(get_str(&mut heap, &a), None);
        assert_eq!(get_str(&mut heap, &b), None);
        assert_eq!(get_str(&mut heap, &c), None);
    }

    #[test]
    fn marksweep_keeps_rooted_and_frees_unrooted_subset() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));
        let c = heap.alloc(Object::string(String::from("c")));

        heap.marksweep(vec![&a, &c]);

        assert_eq!(heap.freelist, vec![1]);
        assert_eq!(heap.slots[0].0, 1);
        assert_eq!(heap.slots[1].0, 2);
        assert!(heap.slots[1].2.is_none());
        assert_eq!(heap.slots[2].0, 1);
        assert_eq!(get_str(&mut heap, &a), Some("a"));
        assert_eq!(get_str(&mut heap, &b), None);
        assert_eq!(get_str(&mut heap, &c), Some("c"));
    }

    #[test]
    fn marksweep_handles_duplicate_roots_safely() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));

        heap.marksweep(vec![&a, &a, &a]);

        assert_eq!(heap.slots[0].0, 1);
        assert_eq!(heap.freelist, vec![1]);
        assert_eq!(get_str(&mut heap, &a), Some("a"));
        assert_eq!(get_str(&mut heap, &b), None);
    }

    #[test]
    fn marksweep_ignores_stale_generation_root_for_reused_slot() {
        let mut heap = Heap::new();
        let h1 = heap.alloc(Object::string(String::from("old")));
        heap.free(h1.index);
        let h2 = heap.alloc(Object::string(String::from("new")));

        heap.marksweep(vec![&h1]);

        assert_eq!(heap.slots[0].0, 3);
        assert!(heap.slots[0].2.is_none());
        assert_eq!(heap.freelist, vec![0]);
        assert_eq!(get_str(&mut heap, &h1), None);
        assert_eq!(get_str(&mut heap, &h2), None);
    }

    #[test]
    fn marksweep_stale_root_does_not_unmark_valid_root_same_slot() {
        let mut heap = Heap::new();
        let h1 = heap.alloc(Object::string(String::from("old")));
        heap.free(h1.index);
        let h2 = heap.alloc(Object::string(String::from("new")));

        heap.marksweep(vec![&h1, &h2]);
        assert_eq!(heap.slots[0].0, 2);
        assert!(heap.freelist.is_empty());
        assert_eq!(get_str(&mut heap, &h2), Some("new"));

        heap.marksweep(vec![&h2, &h1]);
        assert_eq!(heap.slots[0].0, 2);
        assert!(heap.freelist.is_empty());
        assert_eq!(get_str(&mut heap, &h2), Some("new"));
    }

    #[test]
    fn marksweep_ignores_out_of_bounds_root_alongside_valid_roots() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));
        let oob = Handle {
            index: 50,
            generation: 1,
        };

        heap.marksweep(vec![&oob, &a]);

        assert_eq!(heap.freelist, vec![1]);
        assert_eq!(get_str(&mut heap, &a), Some("a"));
        assert_eq!(get_str(&mut heap, &b), None);
    }

    #[test]
    fn marksweep_does_not_double_free_already_freed_slots() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));
        heap.free(a.index);

        heap.marksweep(vec![&b]);

        assert_eq!(heap.slots[0].0, 2);
        assert_eq!(heap.freelist, vec![0]);
        assert_eq!(get_str(&mut heap, &b), Some("b"));
    }

    #[test]
    fn marksweep_twice_in_a_row_is_idempotent_for_roots() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));

        heap.marksweep(vec![&a]);
        heap.marksweep(vec![&a]);

        assert_eq!(heap.slots[0].0, 1);
        assert_eq!(heap.slots[1].0, 2);
        assert_eq!(heap.freelist, vec![1]);
        assert_eq!(get_str(&mut heap, &a), Some("a"));
        assert_eq!(get_str(&mut heap, &b), None);
    }

    #[test]
    fn marksweep_resets_mark_bits_between_cycles() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));

        heap.marksweep(vec![&a]);
        assert!(heap.slots[0].1);
        assert_eq!(get_str(&mut heap, &a), Some("a"));

        heap.marksweep(vec![]);
        assert!(!heap.slots[0].1);
        assert!(heap.slots[0].2.is_none());
        assert_eq!(heap.slots[0].0, 2);
        assert_eq!(heap.freelist, vec![0]);
    }

    #[test]
    fn alloc_after_marksweep_clears_mark_bit_and_reuses_slot() {
        let mut heap = Heap::new();
        let a = heap.alloc(Object::string(String::from("a")));
        let b = heap.alloc(Object::string(String::from("b")));

        heap.marksweep(vec![&a]);
        let c = heap.alloc(Object::string(String::from("c")));

        assert_eq!((c.index, c.generation), (1, 2));
        assert!(!heap.slots[1].1);
        assert!(heap.freelist.is_empty());
        assert_eq!(get_str(&mut heap, &c), Some("c"));
        assert_eq!(get_str(&mut heap, &b), None);
    }

    #[test]
    fn marksweep_then_alloc_cycle_keeps_slot_count_bounded() {
        let mut heap = Heap::new();
        let kept = heap.alloc(Object::string(String::from("kept")));

        for i in 0..10 {
            let _tmp = heap.alloc(Object::string(format!("tmp{i}")));
            heap.marksweep(vec![&kept]);
        }

        assert_eq!(heap.slots.len(), 2);
        assert_eq!(heap.freelist, vec![1]);
        assert_eq!(heap.slots[1].0, 11);
        assert_eq!(get_str(&mut heap, &kept), Some("kept"));
    }

    #[test]
    #[should_panic]
    fn get_out_of_bounds_currently_panics() {
        let mut heap = Heap::new();
        let _ = heap.get(Handle {
            index: 0,
            generation: 1,
        });
    }
}