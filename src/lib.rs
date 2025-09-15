#[cfg(feature = "dyntable")]
pub mod dyntable {

    use dyntable::*;

    #[repr(C)]
    pub struct Foo {
        _private: (),
    }

    impl Foo {
        #[unsafe(export_name = "foo_new")]
        pub extern "C" fn new() -> Foo {
            Self { _private: () }
        }
    }

    #[dyntable(repr = C)]
    pub trait Supertrait {
        extern "C" fn super_method(&self);
    }

    #[dyntable(repr = C)]
    pub trait Subtrait: Supertrait
    where
        dyn Supertrait:,
    {
        extern "C" fn sub_method(&self);
    }

    #[dyntable(repr = C)]
    pub trait DoubleSubtrait: Subtrait
    where
        dyn Subtrait: Supertrait,
    {
        extern "C" fn double_sub_method(&self);
    }

    impl Supertrait for Foo {
        #[unsafe(export_name = "foo_super_method")]
        extern "C" fn super_method(&self) {
            println!("Foo: super!");
        }
    }

    impl Subtrait for Foo {
        #[unsafe(export_name = "foo_sub_method")]
        extern "C" fn sub_method(&self) {
            println!("Foo: sub!");
        }
    }

    impl DoubleSubtrait for Foo {
        #[unsafe(export_name = "foo_double_sub_method")]
        extern "C" fn double_sub_method(&self) {
            println!("Foo: double sub!");
        }
    }

    impl Drop for Foo {
        fn drop(&mut self) {
            println!("Dropping Foo");
        }
    }
}

#[cfg(feature = "cglue")]
pub mod cglue {
    use cglue::*;

    // One annotation for the trait.
    #[cglue_trait]
    pub trait InfoPrinter {
        type Mark;
        fn print_info(&self, mark: Self::Mark);
    }

    #[repr(C)]
    pub struct Info {
        value: usize,
    }

    impl InfoPrinter for Info {
        type Mark = u8;

        #[unsafe(export_name = "info_print_info")]
        fn print_info(&self, mark: Self::Mark) {
            println!("{} - info struct: {}", mark, self.value);
        }
    }

    #[unsafe(export_name = "use_info_printer")]
    pub extern "C" fn use_info_printer<T: InfoPrinter>(printer: &T, mark: T::Mark) {
        println!("Printing info:");
        printer.print_info(mark);
    }
}

#[cfg(feature = "dyntable")]
pub use dyntable::*;

#[cfg(feature = "cglue")]
pub use cglue::*;

#[unsafe(no_mangle)]
pub extern "C" fn register(supertrait: ::dyntable::DynPtr<dyn Supertrait>) {
    unsafe { ::dyntable::DynRef::from_raw(supertrait) }.super_method();
}
