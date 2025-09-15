#include <cstdarg>
#include <cstdint>
#include <cstdlib>
#include <ostream>
#include <new>

struct Foo {

};

/**
 * Layout of a block of memory
 *
 * Stand-in for [`core::alloc::Layout`]
 */
struct MemoryLayout {
    uintptr_t size;
    uintptr_t align;
};

/**
 * Wrapper for the `self` parameter of vtable methods to bound
 * return lifetimes.
 *
 * This struct can be transmuted to and from a raw pointer to
 * the self parameter.
 *
 * # Notes
 * This struct is an implementation detail used to bind output
 * lifetimes of dyntrait methods. You should not need to use it directly.
 */
using DynSelf = void*;

struct SupertraitVTable {
    void (*__drop)(void*);
    MemoryLayout __layout;
    void (*super_method)(DynSelf);
};

struct SubtraitVTable {
    void (*__drop)(void*);
    MemoryLayout __layout;
    VTable __vtable_Supertrait;
    void (*sub_method)(DynSelf);
};

struct DoubleSubtraitVTable {
    void (*__drop)(void*);
    MemoryLayout __layout;
    VTable __vtable_Subtrait;
    void (*double_sub_method)(DynSelf);
};

extern "C" {

Foo foo_new();

void foo_super_method(const Foo *self);

void foo_sub_method(const Foo *self);

void foo_double_sub_method(const Foo *self);

}  // extern "C"
