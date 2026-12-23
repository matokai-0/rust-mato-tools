pub struct StorageRaw {
    pub data: Vec<*mut ()>,
}

impl StorageRaw {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    // insert
    pub fn insert_item_raw(&mut self, index: usize, components: *mut ()) {
        self.data.insert(index, components);
    }
    pub fn insert_item<T>(&mut self, index: usize, components: &mut T) {
        let raw_link = components as *mut T as *mut ();
        self.insert_item_raw(index, raw_link);
    }

    // get raw
    pub fn get_item_raw(&self, index: usize) -> *const () {
        self.data[index]
    }
    pub fn get_item_raw_mut(&mut self, index: usize) -> *mut () {
        self.data[index]
    }

    // get
    pub fn get_item<T>(&self, index: usize) -> &T {
        let ptr = self.get_item_raw(index) as *const T;
        unsafe { &*ptr }
    }
    pub fn get_item_mut<T>(&mut self, index: usize) -> *mut T {
        self.get_item_raw_mut(index) as *mut T
    }
}
