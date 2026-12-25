pub mod arg;
pub mod os;

#[macro_export]
macro_rules! shell {
    ($($cmd:expr);+ $(;)?) => {
        $(
            ::std::process::Command::new("sh")
                .arg("-c")
                .arg($cmd)
                .status()
                .unwrap();
        )*
    };
}

#[repr(C)]
#[doc(hidden)]
pub struct TaskMetadata {

}

#[repr(C)]
#[doc(hidden)]
pub struct CBuffer<T> {
    pub ptr: *mut T,
    pub len: usize,
    pub cap: usize
}

impl<T> CBuffer<T> {
    pub fn from_vec(vec: Vec<T>) -> Self {
        let (ptr, len, cap) = vec.into_raw_parts();

        Self {
            ptr,
            len,
            cap
        }
    }
}

pub use gnaw_lib_macros::task;