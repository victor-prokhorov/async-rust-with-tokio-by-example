#![allow(
    clippy::needless_borrow,
    reason = "it simplifies helper function typing by a lot"
)]
use std::marker::PhantomPinned;
use std::pin::Pin; // this helps us to make our data `!Unpin`

#[derive(Debug)]
struct Test {
    string: String,
    ptr_to_string: *const String,
    _marker: PhantomPinned, // we need this to make our type `!Unpin`
}

impl Test {
    fn new(txt: &str) -> Test {
        Test {
            string: String::from(txt),
            ptr_to_string: std::ptr::null(),
            _marker: PhantomPinned, // This makes our type `!Unpin`
        }
    }

    fn new_pinned(txt: &str) -> Pin<Box<Test>> {
        let test = Test {
            string: String::from(txt),
            ptr_to_string: std::ptr::null(),
            _marker: PhantomPinned, // This makes our type `!Unpin`
        };
        let mut pinned = Box::pin(test);
        let self_ptr: *const String = &pinned.string;
        unsafe { pinned.as_mut().get_unchecked_mut().ptr_to_string = self_ptr };
        pinned
    }

    fn self_reference(&mut self) {
        self.ptr_to_string = &self.string;
    }
}

fn print_test_struct(test: &Test, label: &str) {
    println!(
        "{label}.string = value: {},\t\t\t--- address: {:p}",
        test.string, &test.string
    );
    unsafe {
        println!(
            "{label}.ref_string = value: {:p},\t--- address: {:p}, --- deref to: {}",
            //                    value as it is in memory (where it is stored)
            //
            //                                      the address at which it is stored (at which
            //                                      address it points to)
            //
            //                                                         the value we have when we
            //                                                         follow the pointer (the
            //                                                         actual `String`)
            test.ptr_to_string,
            &test.ptr_to_string,
            *test.ptr_to_string
        );
    }
}

fn main() {
    let mut a = Test::new("a");
    a.self_reference();
    let mut b = Test::new("b");
    b.self_reference();
    println!("# initial values:");
    print_test_struct(&a, "a");
    print_test_struct(&b, "b");
    println!("-------------------------------------");
    std::mem::swap(&mut a, &mut b);
    println!("# swaped values:");
    print_test_struct(&a, "a");
    print_test_struct(&b, "b");
    println!("-------------------------------------");

    // NOTE: this does not trigger the compiler error
    let mut a = Test::new_pinned("a");
    let mut b = Test::new_pinned("b");
    println!("# initial values:");
    print_test_struct(&a, "a");
    print_test_struct(&b, "b");
    println!("-------------------------------------");
    // because we swapping on the stack
    let a = &mut a;
    let b = &mut b;
    std::mem::swap(a, b);
    println!("# swaped values:");
    print_test_struct(&a, "a");
    print_test_struct(&b, "b");
    println!("-------------------------------------");

    let mut a = Test::new("a");
    a.self_reference();
    let mut b = Test::new("b");
    b.self_reference();
    let mut _a = unsafe { Pin::new_unchecked(&mut a) };
    let mut _b = unsafe { Pin::new_unchecked(&mut b) };
    // `PhantomPinned` cannot be unpinned
    // let mut a = a.get_mut();
    // let mut b = b.get_mut();
    // std::mem::swap(a, b);
}
