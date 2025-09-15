#![feature(prelude_import)]
#[macro_use]
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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

    pub trait Supertrait {
        extern "C" fn super_method(&self);
    }
    #[allow(non_snake_case, non_camel_case_types)]
    #[repr(C)]
    pub struct SupertraitVTable {
        pub __drop: unsafe extern "C" fn(*mut ::core::ffi::c_void),
        pub __layout: ::dyntable::alloc::MemoryLayout,
        pub super_method: extern "C" fn(::dyntable::DynSelf),
        pub __generics: ::core::marker::PhantomData<()>,
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::VTable for SupertraitVTable {
        type Bounds = dyn ::dyntable::__private::NoBounds;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Supertrait {
        type VTable = SupertraitVTable;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Supertrait + ::core::marker::Send {
        type VTable = ::dyntable::__private::SendVTable<SupertraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Supertrait + ::core::marker::Sync {
        type VTable = ::dyntable::__private::SyncVTable<SupertraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Supertrait + ::core::marker::Send + ::core::marker::Sync {
        type VTable = ::dyntable::__private::SendSyncVTable<SupertraitVTable>;
    }
    #[allow(non_camel_case_types)]
    unsafe trait __DynTrait_Supertrait<'v, V: 'v + ::dyntable::VTable> {
        const VTABLE: V;
        const STATIC_VTABLE: &'v V;
    }
    #[allow(non_camel_case_types)]
    unsafe impl<'__dyn_vtable, __DynTrait>
        ::dyntable::__private::DynTraitProxy<'__dyn_vtable, SupertraitVTable>
        for ::dyntable::__private::DynImplTarget<__DynTrait, SupertraitVTable>
    where
        __DynTrait: __DynTrait_Supertrait<'__dyn_vtable, SupertraitVTable>,
    {
        const VTABLE: SupertraitVTable = __DynTrait::VTABLE;
        const STATIC_VTABLE: &'__dyn_vtable SupertraitVTable = __DynTrait::STATIC_VTABLE;
    }
    #[allow(non_camel_case_types)]
    unsafe impl<'__dyn_vtable, __DynTarget> __DynTrait_Supertrait<'__dyn_vtable, SupertraitVTable>
        for __DynTarget
    where
        __DynTarget: Supertrait,
    {
        const STATIC_VTABLE: &'__dyn_vtable SupertraitVTable =
            &<Self as __DynTrait_Supertrait<'__dyn_vtable, SupertraitVTable>>::VTABLE;
        const VTABLE: SupertraitVTable = SupertraitVTable {
            __drop: {
                unsafe extern "C" fn thunk<T>(ptr: *mut ::core::ffi::c_void) {
                    ::core::ptr::drop_in_place(ptr as *mut T)
                }
                thunk::<Self>
            },
            __layout: ::dyntable::alloc::MemoryLayout::new::<Self>(),
            super_method: unsafe { ::core::mem::transmute(Self::super_method as extern "C" fn(_)) },
            __generics: ::core::marker::PhantomData,
        };
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::AssociatedDrop for SupertraitVTable {
        #[inline(always)]
        unsafe fn virtual_drop(&self, instance: *mut ::core::ffi::c_void) {
            (self.__drop)(instance)
        }
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::AssociatedLayout for SupertraitVTable {
        #[inline(always)]
        fn virtual_layout(&self) -> ::dyntable::alloc::MemoryLayout {
            self.__layout
        }
    }
    #[allow(non_camel_case_types)]
    impl<__AsDyn, __DynRepr> Supertrait for __AsDyn
    where
        __AsDyn: ::dyntable::AsDyn<dyn Supertrait, Repr = __DynRepr>,
        __DynRepr: ::dyntable::VTableRepr + ?::core::marker::Sized + Supertrait,
        <__DynRepr as ::dyntable::VTableRepr>::VTable: ::dyntable::SubTable<SupertraitVTable>,
    {
        #[inline(always)]
        extern "C" fn super_method(&self) {
            unsafe {
                (::dyntable::SubTable::<
                    <(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable,
                >::subtable(
                    &*::dyntable::AsDyn::<(dyn Supertrait + 'static)>::dyn_vtable(self)
                )
                .super_method)(::dyntable::DynSelf::from_raw(::dyntable::AsDyn::<
                    (dyn Supertrait + 'static),
                >::dyn_ptr(
                    self
                )))
            }
        }
    }

    pub trait Subtrait: Supertrait {
        extern "C" fn sub_method(&self);
    }
    #[allow(non_snake_case, non_camel_case_types)]
    #[repr(C)]
    pub struct SubtraitVTable {
        pub __drop: unsafe extern "C" fn(*mut ::core::ffi::c_void),
        pub __layout: ::dyntable::alloc::MemoryLayout,
        __vtable_Supertrait: <(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable,
        pub sub_method: extern "C" fn(::dyntable::DynSelf),
        pub __generics: ::core::marker::PhantomData<()>,
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::VTable for SubtraitVTable {
        type Bounds = dyn Supertrait;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Subtrait {
        type VTable = SubtraitVTable;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Subtrait + ::core::marker::Send {
        type VTable = ::dyntable::__private::SendVTable<SubtraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Subtrait + ::core::marker::Sync {
        type VTable = ::dyntable::__private::SyncVTable<SubtraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn Subtrait + ::core::marker::Send + ::core::marker::Sync {
        type VTable = ::dyntable::__private::SendSyncVTable<SubtraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::SubTable<<(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable>
        for SubtraitVTable
    {
        #[inline(always)]
        fn subtable(&self) -> &<(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable {
            &self.__vtable_Supertrait
        }
    }
    #[allow(non_camel_case_types)]
    unsafe trait __DynTrait_Subtrait<'v, V: 'v + ::dyntable::VTable> {
        const VTABLE: V;
        const STATIC_VTABLE: &'v V;
    }
    #[allow(non_camel_case_types)]
    unsafe impl<'__dyn_vtable, __DynTrait>
        ::dyntable::__private::DynTraitProxy<'__dyn_vtable, SubtraitVTable>
        for ::dyntable::__private::DynImplTarget<__DynTrait, SubtraitVTable>
    where
        __DynTrait: __DynTrait_Subtrait<'__dyn_vtable, SubtraitVTable>,
    {
        const VTABLE: SubtraitVTable = __DynTrait::VTABLE;
        const STATIC_VTABLE: &'__dyn_vtable SubtraitVTable = __DynTrait::STATIC_VTABLE;
    }
    #[allow(non_camel_case_types)]
    unsafe impl<'__dyn_vtable, __DynTarget> __DynTrait_Subtrait<'__dyn_vtable, SubtraitVTable>
        for __DynTarget
    where
        __DynTarget: Subtrait,
    {
        const STATIC_VTABLE: &'__dyn_vtable SubtraitVTable =
            &<Self as __DynTrait_Subtrait<'__dyn_vtable, SubtraitVTable>>::VTABLE;
        const VTABLE: SubtraitVTable = SubtraitVTable {
            __drop: {
                unsafe extern "C" fn thunk<T>(ptr: *mut ::core::ffi::c_void) {
                    ::core::ptr::drop_in_place(ptr as *mut T)
                }
                thunk::<Self>
            },
            __layout: ::dyntable::alloc::MemoryLayout::new::<Self>(),
            __vtable_Supertrait: <Self as ::dyntable::DynTrait<
                <(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable,
            >>::VTABLE,
            sub_method: unsafe { ::core::mem::transmute(Self::sub_method as extern "C" fn(_)) },
            __generics: ::core::marker::PhantomData,
        };
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::AssociatedDrop for SubtraitVTable {
        #[inline(always)]
        unsafe fn virtual_drop(&self, instance: *mut ::core::ffi::c_void) {
            (self.__drop)(instance)
        }
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::AssociatedLayout for SubtraitVTable {
        #[inline(always)]
        fn virtual_layout(&self) -> ::dyntable::alloc::MemoryLayout {
            self.__layout
        }
    }
    #[allow(non_camel_case_types)]
    impl<__AsDyn, __DynRepr> Subtrait for __AsDyn
    where
        __AsDyn: ::dyntable::AsDyn<dyn Subtrait, Repr = __DynRepr>
            + ::dyntable::AsDyn<(dyn Supertrait + 'static), Repr = __DynRepr>,
        __DynRepr: ::dyntable::VTableRepr + ?::core::marker::Sized + Subtrait,
        <__DynRepr as ::dyntable::VTableRepr>::VTable: ::dyntable::SubTable<SubtraitVTable>
            + ::dyntable::SubTable<<(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable>,
        <<__DynRepr as ::dyntable::VTableRepr>::VTable as ::dyntable::VTable>::Bounds: Supertrait,
    {
        #[inline(always)]
        extern "C" fn sub_method(&self) {
            unsafe {
                (::dyntable::SubTable::<<(dyn Subtrait + 'static) as
                                    ::dyntable::VTableRepr>::VTable>::subtable(&*::dyntable::AsDyn::<(dyn Subtrait +
                                                'static)>::dyn_vtable(self)).sub_method)(::dyntable::DynSelf::from_raw(::dyntable::AsDyn::<(dyn Subtrait +
                                'static)>::dyn_ptr(self)))
            }
        }
    }

    pub trait DoubleSubtrait: Subtrait {
        extern "C" fn double_sub_method(&self);
    }
    #[allow(non_snake_case, non_camel_case_types)]
    #[repr(C)]
    pub struct DoubleSubtraitVTable {
        pub __drop: unsafe extern "C" fn(*mut ::core::ffi::c_void),
        pub __layout: ::dyntable::alloc::MemoryLayout,
        __vtable_Subtrait: <(dyn Subtrait + 'static) as ::dyntable::VTableRepr>::VTable,
        pub double_sub_method: extern "C" fn(::dyntable::DynSelf),
        pub __generics: ::core::marker::PhantomData<()>,
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::VTable for DoubleSubtraitVTable {
        type Bounds = dyn Subtrait;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn DoubleSubtrait {
        type VTable = DoubleSubtraitVTable;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn DoubleSubtrait + ::core::marker::Send {
        type VTable = ::dyntable::__private::SendVTable<DoubleSubtraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn DoubleSubtrait + ::core::marker::Sync {
        type VTable = ::dyntable::__private::SyncVTable<DoubleSubtraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::VTableRepr for dyn DoubleSubtrait + ::core::marker::Send + ::core::marker::Sync {
        type VTable = ::dyntable::__private::SendSyncVTable<DoubleSubtraitVTable>;
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::SubTable<<(dyn Subtrait + 'static) as ::dyntable::VTableRepr>::VTable>
        for DoubleSubtraitVTable
    {
        #[inline(always)]
        fn subtable(&self) -> &<(dyn Subtrait + 'static) as ::dyntable::VTableRepr>::VTable {
            &self.__vtable_Subtrait
        }
    }
    #[allow(non_camel_case_types)]
    impl ::dyntable::SubTable<<(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable>
        for DoubleSubtraitVTable
    {
        #[inline(always)]
        fn subtable(&self) -> &<(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable {
            ::dyntable::SubTable::<<(dyn Subtrait + 'static) as
                        ::dyntable::VTableRepr>::VTable>::subtable(self).subtable()
        }
    }
    #[allow(non_camel_case_types)]
    unsafe trait __DynTrait_DoubleSubtrait<'v, V: 'v + ::dyntable::VTable> {
        const VTABLE: V;
        const STATIC_VTABLE: &'v V;
    }
    #[allow(non_camel_case_types)]
    unsafe impl<'__dyn_vtable, __DynTrait>
        ::dyntable::__private::DynTraitProxy<'__dyn_vtable, DoubleSubtraitVTable>
        for ::dyntable::__private::DynImplTarget<__DynTrait, DoubleSubtraitVTable>
    where
        __DynTrait: __DynTrait_DoubleSubtrait<'__dyn_vtable, DoubleSubtraitVTable>,
    {
        const VTABLE: DoubleSubtraitVTable = __DynTrait::VTABLE;
        const STATIC_VTABLE: &'__dyn_vtable DoubleSubtraitVTable = __DynTrait::STATIC_VTABLE;
    }
    #[allow(non_camel_case_types)]
    unsafe impl<'__dyn_vtable, __DynTarget>
        __DynTrait_DoubleSubtrait<'__dyn_vtable, DoubleSubtraitVTable> for __DynTarget
    where
        __DynTarget: DoubleSubtrait,
    {
        const STATIC_VTABLE: &'__dyn_vtable DoubleSubtraitVTable =
            &<Self as __DynTrait_DoubleSubtrait<'__dyn_vtable, DoubleSubtraitVTable>>::VTABLE;
        const VTABLE: DoubleSubtraitVTable = DoubleSubtraitVTable {
            __drop: {
                unsafe extern "C" fn thunk<T>(ptr: *mut ::core::ffi::c_void) {
                    ::core::ptr::drop_in_place(ptr as *mut T)
                }
                thunk::<Self>
            },
            __layout: ::dyntable::alloc::MemoryLayout::new::<Self>(),
            __vtable_Subtrait: <Self as ::dyntable::DynTrait<
                <(dyn Subtrait + 'static) as ::dyntable::VTableRepr>::VTable,
            >>::VTABLE,
            double_sub_method: unsafe {
                ::core::mem::transmute(Self::double_sub_method as extern "C" fn(_))
            },
            __generics: ::core::marker::PhantomData,
        };
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::AssociatedDrop for DoubleSubtraitVTable {
        #[inline(always)]
        unsafe fn virtual_drop(&self, instance: *mut ::core::ffi::c_void) {
            (self.__drop)(instance)
        }
    }
    #[allow(non_camel_case_types)]
    unsafe impl ::dyntable::AssociatedLayout for DoubleSubtraitVTable {
        #[inline(always)]
        fn virtual_layout(&self) -> ::dyntable::alloc::MemoryLayout {
            self.__layout
        }
    }
    #[allow(non_camel_case_types)]
    impl<__AsDyn, __DynRepr> DoubleSubtrait for __AsDyn
    where
        __AsDyn: ::dyntable::AsDyn<dyn DoubleSubtrait, Repr = __DynRepr>
            + ::dyntable::AsDyn<(dyn Subtrait + 'static), Repr = __DynRepr>
            + ::dyntable::AsDyn<(dyn Supertrait + 'static), Repr = __DynRepr>,
        __DynRepr: ::dyntable::VTableRepr + ?::core::marker::Sized + DoubleSubtrait,
        <__DynRepr as ::dyntable::VTableRepr>::VTable: ::dyntable::SubTable<DoubleSubtraitVTable>
            + ::dyntable::SubTable<<(dyn Subtrait + 'static) as ::dyntable::VTableRepr>::VTable>
            + ::dyntable::SubTable<<(dyn Supertrait + 'static) as ::dyntable::VTableRepr>::VTable>,
        <<__DynRepr as ::dyntable::VTableRepr>::VTable as ::dyntable::VTable>::Bounds: Subtrait,
    {
        #[inline(always)]
        extern "C" fn double_sub_method(&self) {
            unsafe {
                (::dyntable::SubTable::<
                    <(dyn DoubleSubtrait + 'static) as ::dyntable::VTableRepr>::VTable,
                >::subtable(
                    &*::dyntable::AsDyn::<(dyn DoubleSubtrait + 'static)>::dyn_vtable(self),
                )
                .double_sub_method)(::dyntable::DynSelf::from_raw(
                    ::dyntable::AsDyn::<(dyn DoubleSubtrait + 'static)>::dyn_ptr(self),
                ))
            }
        }
    }

    impl Supertrait for Foo {
        #[unsafe(export_name = "foo_super_method")]
        extern "C" fn super_method(&self) {
            // One annotation for the trait.

            {
                ::std::io::_print(format_args!("Foo: super!\n"));
            };
        }
    }
    impl Subtrait for Foo {
        #[unsafe(export_name = "foo_sub_method")]
        extern "C" fn sub_method(&self) {
            {
                ::std::io::_print(format_args!("Foo: sub!\n"));
            };
        }
    }
    impl DoubleSubtrait for Foo {
        #[unsafe(export_name = "foo_double_sub_method")]
        extern "C" fn double_sub_method(&self) {
            {
                ::std::io::_print(format_args!("Foo: double sub!\n"));
            };
        }
    }
    impl Drop for Foo {
        fn drop(&mut self) {
            {
                ::std::io::_print(format_args!("Dropping Foo\n"));
            };
        }
    }
}
pub use dyntable::*;
#[unsafe(no_mangle)]
pub extern "C" fn register(supertrait: ::dyntable::DynPtr<dyn Supertrait>) {
    unsafe { ::dyntable::DynRef::from_raw(supertrait) }.super_method();
}
