use std::hint::black_box;

use dyntable::{DynPtr, DynRef};
use dyntable_fun::{DoubleSubtrait, Foo, Subtrait, Supertrait, register};

fn main() {
    let mut foo = Foo::new();
    let foo_double_subtrait: DynRef<dyn DoubleSubtrait> = black_box(DynRef::from(&foo));
    black_box(foo_double_subtrait.double_sub_method());
    let foo_subtrait: DynRef<dyn Subtrait> = black_box(DynRef::upcast(foo_double_subtrait));
    black_box(foo_subtrait.sub_method());
    let foo_supertrait: DynRef<dyn Supertrait> = black_box(DynRef::upcast(foo_subtrait));
    black_box(foo_supertrait.super_method());

    black_box(register(black_box(DynPtr::new(&mut foo))))
}
