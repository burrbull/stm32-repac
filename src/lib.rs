mod macros;

pub mod adc;
pub mod gpio;
#[cfg(any(feature = "hrtim_v1", feature = "hrtim_v1_1", feature = "hrtim_v2"))]
pub mod hrtim;
pub mod uart;

cfg_select! {
    feature = "c0" => {
        pub use stm32c0 as pac_crate;
    }
    feature = "f0" => {
        pub use stm32f0 as pac_crate;
    }
    feature = "f1" => {
        pub use stm32f1 as pac_crate;
    }
    feature = "f2" => {
        pub use stm32f2 as pac_crate;
    }
    feature = "f3" => {
        pub use stm32f3 as pac_crate;
    }
    feature = "f4" => {
        pub use stm32f4 as pac_crate;
    }
    feature = "f7" => {
        pub use stm32f7 as pac_crate;
    }
    feature = "g0" => {
        pub use stm32g0 as pac_crate;
    }
    feature = "g4" => {
        pub use stm32g4 as pac_crate;
    }
    feature = "h5" => {
        pub use stm32h5 as pac_crate;
    }
    any(feature = "h7", feature = "h7plus") => {
        pub use stm32h7 as pac_crate;
    }
    feature = "l0" => {
        pub use stm32l0 as pac_crate;
    }
    feature = "l1" => {
        pub use stm32l1 as pac_crate;
    }
    any(feature = "l4", feature = "l4plus") => {
        pub use stm32l4 as pac_crate;
    }
    feature = "l5" => {
        pub use stm32l5 as pac_crate;
    }
    feature = "mp1" => {
        pub use stm32mp1 as pac_crate;
    }
    feature = "n6" => {
        pub use stm32n6 as pac_crate;
    }
    feature = "u0" => {
        pub use stm32u0 as pac_crate;
    }
    feature = "u5" => {
        pub use stm32u5 as pac_crate;
    }
    feature = "wl" => {
        pub use stm32wl as pac_crate;
    }
    feature = "wb" => {
        pub use stm32wb as pac_crate;
    }
}

macro_rules! pac {
    ($name:ident) => {
        #[doc = concat!("Re-export of the [svd2rust](https://crates.io/crates/svd2rust) auto-generated API for the ", stringify!($name), " peripherals.")]
        pub use pac_crate::$name as pac;
    };
}

cfg_select! {
    feature = "c011" => {
        pac!(stm32c011);
    }
    feature = "c031" => {
        pac!(stm32c031);
    }
    feature = "c071" => {
        pac!(stm32c071);
    }
    feature = "f0x0" => {
        pac!(stm32f0x0);
    }
    feature = "f0x1" => {
        pac!(stm32f0x1);
    }
    feature = "f0x2" => {
        pac!(stm32f0x2);
    }
    feature = "f0x8" => {
        pac!(stm32f0x8);
    }
    feature = "f100" => {
        pac!(stm32f100);
    }
    feature = "f101" => {
        pac!(stm32f101);
    }
    feature = "f103" => {
        pac!(stm32f103);
    }
    feature = "f107" => {
        pac!(stm32f107);
    }
    feature = "f215" => {
        pac!(stm32f215);
    }
    feature = "f217" => {
        pac!(stm32f217);
    }
    feature = "f301" => {
        pac!(stm32f301);
    }
    feature = "f302" => {
        pac!(stm32f302);
    }
    feature = "f303" => {
        pac!(stm32f303);
    }
    feature = "f334" => {
        pac!(stm32f3x4);
    }
    feature = "f373" => {
        pac!(stm32f373);
    }
    feature = "f401" => {
        pac!(stm32f401);
    }
    feature = "f405" => {
        pac!(stm32f405);
    }
    feature = "f407" => {
        pac!(stm32f407);
    }
    feature = "f410" => {
        pac!(stm32f410);
    }
    feature = "f411" => {
        pac!(stm32f411);
    }
    feature = "f412" => {
        pac!(stm32f412);
    }
    feature = "f413" => {
        pac!(stm32f413);
    }
    feature = "f427" => {
        pac!(stm32f427);
    }
    feature = "f429" => {
        pac!(stm32f429);
    }
    feature = "f446" => {
        pac!(stm32f446);
    }
    feature = "f469" => {
        pac!(stm32f469);
    }
    feature = "f722" => {
        pac!(stm32f722);
    }
    feature = "f723" => {
        pac!(stm32f723);
    }
    feature = "f730" => {
        pac!(stm32f730);
    }
    feature = "f732" => {
        pac!(stm32f732);
    }
    feature = "f733" => {
        pac!(stm32f733);
    }
    feature = "f745" => {
        pac!(stm32f745);
    }
    feature = "f746" => {
        pac!(stm32f746);
    }
    feature = "f750" => {
        pac!(stm32f750);
    }
    feature = "f756" => {
        pac!(stm32f756);
    }
    feature = "f765" => {
        pac!(stm32f765);
    }
    feature = "f767" => {
        pac!(stm32f767);
    }
    feature = "f769" => {
        pac!(stm32f769);
    }
    feature = "f777" => {
        pac!(stm32f777);
    }
    feature = "f778" => {
        pac!(stm32f778);
    }
    feature = "f779" => {
        pac!(stm32f779);
    }
    feature = "g030" => {
        pac!(stm32g030);
    }
    feature = "g031" => {
        pac!(stm32g031);
    }
    feature = "g041" => {
        pac!(stm32g041);
    }
    feature = "g050" => {
        pac!(stm32g050);
    }
    feature = "g051" => {
        pac!(stm32g051);
    }
    feature = "g061" => {
        pac!(stm32g061);
    }
    feature = "g070" => {
        pac!(stm32g070);
    }
    feature = "g071" => {
        pac!(stm32g071);
    }
    feature = "g081" => {
        pac!(stm32g081);
    }
    feature = "g0b0" => {
        pac!(stm32g0b0);
    }
    feature = "g0b1" => {
        pac!(stm32g0b1);
    }
    feature = "g0c1" => {
        pac!(stm32g0c1);
    }
    feature = "g431" => {
        pac!(stm32g431);
    }
    feature = "g441" => {
        pac!(stm32g441);
    }
    feature = "g471" => {
        pac!(stm32g471);
    }
    feature = "g473" => {
        pac!(stm32g473);
    }
    feature = "g474" => {
        pac!(stm32g474);
    }
    feature = "g483" => {
        pac!(stm32g483);
    }
    feature = "g484" => {
        pac!(stm32g484);
    }
    feature = "g491" => {
        pac!(stm32g491);
    }
    feature = "g4a1" => {
        pac!(stm32g4a1);
    }
    feature = "h503" => {
        pac!(stm32h503);
    }
    feature = "h523" => {
        pac!(stm32h523);
    }
    feature = "h533" => {
        pac!(stm32h533);
    }
    feature = "h562" => {
        pac!(stm32h562);
    }
    feature = "h563" => {
        pac!(stm32h563);
    }
    feature = "h573" => {
        pac!(stm32h573);
    }
    feature = "h723" => {
        pac!(stm32h723);
    }
    feature = "h725" => {
        pac!(stm32h725);
    }
    feature = "h730" => {
        pac!(stm32h730);
    }
    feature = "h733" => {
        pac!(stm32h733);
    }
    feature = "h735" => {
        pac!(stm32h735);
    }
    feature = "h742" => {
        pac!(stm32h742);
    }
    feature = "h743" => {
        pac!(stm32h743);
    }
    feature = "h743v" => {
        pac!(stm32h743v);
    }
    feature = "h745" => {
        pac!(stm32h745cm4);
    }
    feature = "h745cm7" => {
        pac!(stm32h745cm7);
    }
    feature = "h747" => {
        pac!(stm32h747cm4);
    }
    feature = "h747cm7" => {
        pac!(stm32h747cm7);
    }
    feature = "h750" => {
        pac!(stm32h750);
    }
    feature = "h753" => {
        pac!(stm32h753);
    }
    feature = "h753v" => {
        pac!(stm32h753);
    }
    feature = "h755" => {
        pac!(stm32h755cm4);
    }
    feature = "h755cm7" => {
        pac!(stm32h755cm7);
    }
    feature = "h757" => {
        pac!(stm32h757cm4);
    }
    feature = "h757cm7" => {
        pac!(stm32h757cm7);
    }
    feature = "h7a3" => {
        pac!(stm32h7a3);
    }
    feature = "h7b0" => {
        pac!(stm32h7b0);
    }
    feature = "h7b3" => {
        pac!(stm32h7b3);
    }
    feature = "h7r" => {
        pac!(stm32h7r);
    }
    feature = "h7s" => {
        pac!(stm32h7s);
    }
    feature = "l0x0" => {
        pac!(stm32l0x0);
    }
    feature = "l0x1" => {
        pac!(stm32l0x1);
    }
    feature = "l0x2" => {
        pac!(stm32l0x2);
    }
    feature = "l0x3" => {
        pac!(stm32l0x3);
    }
    feature = "l100" => {
        pac!(stm32l100);
    }
    feature = "l151" => {
        pac!(stm32l151);
    }
    feature = "l152" => {
        pac!(stm32l152);
    }
    feature = "l162" => {
        pac!(stm32l162);
    }
    feature = "l412" => {
        pac!(stm32l412);
    }
    feature = "l4x1" => {
        pac!(stm32l4x1);
    }
    feature = "l4x2" => {
        pac!(stm32l4x2);
    }
    feature = "l4x3" => {
        pac!(stm32l4x3);
    }
    feature = "l4x5" => {
        pac!(stm32l4x5);
    }
    feature = "l4x6" => {
        pac!(stm32l4x6);
    }
    feature = "l4p5" => {
        pac!(stm32l4p5);
    }
    feature = "l4r5" => {
        pac!(stm32l4r5);
    }
    feature = "l4r9" => {
        pac!(stm32l4r9);
    }
    feature = "l552" => {
        pac!(stm32l552);
    }
    feature = "l562" => {
        pac!(stm32l562);
    }
    feature = "mp153" => {
        pac!(stm32mp153);
    }
    feature = "mp157" => {
        pac!(stm32mp157);
    }
    feature = "n645" => {
        pac!(stm32n645);
    }
    feature = "n647" => {
        pac!(stm32n647);
    }
    feature = "n655" => {
        pac!(stm32n655);
    }
    feature = "n657" => {
        pac!(stm32n657);
    }
    feature = "u031" => {
        pac!(stm32u031);
    }
    feature = "u073" => {
        pac!(stm32u073);
    }
    feature = "u083" => {
        pac!(stm32u083);
    }
    feature = "u535" => {
        pac!(stm32u535);
    }
    feature = "u545" => {
        pac!(stm32u545);
    }
    feature = "u575" => {
        pac!(stm32u575);
    }
    feature = "u585" => {
        pac!(stm32u585);
    }
    feature = "u595" => {
        pac!(stm32u595);
    }
    feature = "u599" => {
        pac!(stm32u599);
    }
    feature = "u5a5" => {
        pac!(stm32u5a5);
    }
    feature = "u5a9" => {
        pac!(stm32u5a9);
    }
    feature = "wl5x_cm0p" => {
        pac!(stm32wl5x_cm0p);
    }
    feature = "wl5x_cm4" => {
        pac!(stm32wl5x_cm4);
    }
    feature = "wle5" => {
        pac!(stm32wle5);
    }
    feature = "wb55" => {
        pac!(stm32wb55);
    }
}

mod sealed {
    pub trait Sealed {}
}
use pac_crate::Periph;
use sealed::Sealed;

impl<RB, const A: usize> Sealed for Periph<RB, A> {}

pub trait Ptr: Sealed {
    /// RegisterBlock structure
    type RB;
    /// Pointer to the register block
    const PTR: *const Self::RB;
    /// Return the pointer to the register block
    #[inline(always)]
    fn ptr() -> *const Self::RB {
        Self::PTR
    }
}

impl<RB, const A: usize> Ptr for Periph<RB, A> {
    type RB = RB;
    const PTR: *const Self::RB = Self::PTR;
}

pub trait Steal: Sealed {
    /// Steal an instance of this peripheral
    ///
    /// # Safety
    ///
    /// Ensure that the new instance of the peripheral cannot be used in a way
    /// that may race with any existing instances, for example by only
    /// accessing read-only or write-only registers, or by consuming the
    /// original peripheral and using critical sections to coordinate
    /// access between multiple new instances.
    ///
    /// Additionally the HAL may rely on only one
    /// peripheral instance existing to ensure memory safety; ensure
    /// no stolen instances are passed to such software.
    unsafe fn steal() -> Self;
}

impl<RB, const A: usize> Steal for Periph<RB, A> {
    #[inline(always)]
    unsafe fn steal() -> Self {
        unsafe { Self::steal() }
    }
}
