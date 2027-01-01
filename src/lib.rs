mod macros;

pub mod adc;
pub mod gpio;
#[cfg(any(feature = "hrtim_v1", feature = "hrtim_v1_1", feature = "hrtim_v2"))]
pub mod hrtim;
pub mod uart;

cfg_select! {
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
    feature = "g4" => {
        pub use stm32g4 as pac_crate;
    }
    feature = "h7" => {
        pub use stm32h7 as pac_crate;
    }
}

macro_rules! pac {
    ($name:ident, $s:literal) => {
        #[doc = concat!("Re-export of the [svd2rust](https://crates.io/crates/svd2rust) auto-generated API for the ", $s, " peripherals.")]
        pub use pac_crate::$name as pac;
    };
}

cfg_select! {
    feature = "f0x0" => {
        pac!(stm32f0x0, "stm32f0x0");
    }
    feature = "f0x1" => {
        pac!(stm32f0x1, "stm32f0x1");
    }
    feature = "f0x2" => {
        pac!(stm32f0x2, "stm32f0x2");
    }
    feature = "f0x8" => {
        pac!(stm32f0x8, "stm32f0x8");
    }
    feature = "f100" => {
        pac!(stm32f100, "stm32f100");
    }
    feature = "f101" => {
        pac!(stm32f101, "stm32f101");
    }
    feature = "f103" => {
        pac!(stm32f103, "stm32f103");
    }
    feature = "f105" => {
        pac!(stm32f107, "stm32f105");
    }
    feature = "f107" => {
        pac!(stm32f107, "stm32f107");
    }
    feature = "f215" => {
        pac!(stm32f215, "stm32f215");
    }
    feature = "f217" => {
        pac!(stm32f217, "stm32f217");
    }
    feature = "f301" => {
        pac!(stm32f301, "stm32f301");
    }
    feature = "f302" => {
        pac!(stm32f302, "stm32f302");
    }
    feature = "f303" => {
        pac!(stm32f303, "stm32f303");
    }
    feature = "f334" => {
        pac!(stm32f3x4, "stm32f334");
    }
    feature = "f373" => {
        pac!(stm32f373, "stm32f373");
    }
    feature = "f401" => {
        pac!(stm32f401, "stm32f401");
    }
    feature = "f405" => {
        pac!(stm32f405, "stm32f405");
    }
    feature = "f407" => {
        pac!(stm32f407, "stm32f407");
    }
    feature = "f410" => {
        pac!(stm32f410, "stm32f410");
    }
    feature = "f411" => {
        pac!(stm32f411, "stm32f411");
    }
    feature = "f412" => {
        pac!(stm32f412, "stm32f412");
    }
    feature = "f413" => {
        pac!(stm32f413, "stm32f413");
    }
    feature = "f415" => {
        pac!(stm32f405, "stm32f415");
    }
    feature = "f417" => {
        pac!(stm32f407, "stm32f417");
    }
    feature = "f423" => {
        pac!(stm32f413, "stm32f423");
    }
    feature = "f427" => {
        pac!(stm32f427, "stm32f427");
    }
    feature = "f429" => {
        pac!(stm32f429, "stm32f429");
    }
    feature = "f437" => {
        pac!(stm32f427, "stm32f437");
    }
    feature = "f439" => {
        pac!(stm32f429, "stm32f439");
    }
    feature = "f446" => {
        pac!(stm32f446, "stm32f446");
    }
    feature = "f469" => {
        pac!(stm32f469, "stm32f469");
    }
    feature = "f479" => {
        pac!(stm32f469, "stm32f479");
    }
    feature = "f722" => {
        pac!(stm32f722, "stm32f722");
    }
    feature = "f723" => {
        pac!(stm32f723, "stm32f723");
    }
    feature = "f730" => {
        pac!(stm32f730, "stm32f730");
    }
    feature = "f732" => {
        pac!(stm32f732, "stm32f732");
    }
    feature = "f733" => {
        pac!(stm32f733, "stm32f733");
    }
    feature = "f745" => {
        pac!(stm32f745, "stm32f745");
    }
    feature = "f746" => {
        pac!(stm32f746, "stm32f746");
    }
    feature = "f750" => {
        pac!(stm32f750, "stm32f750");
    }
    feature = "f756" => {
        pac!(stm32f756, "stm32f756");
    }
    feature = "f765" => {
        pac!(stm32f765, "stm32f765");
    }
    feature = "f767" => {
        pac!(stm32f767, "stm32f767");
    }
    feature = "f769" => {
        pac!(stm32f769, "stm32f769");
    }
    feature = "f777" => {
        pac!(stm32f777, "stm32f777");
    }
    feature = "f778" => {
        pac!(stm32f778, "stm32f778");
    }
    feature = "f779" => {
        pac!(stm32f779, "stm32f779");
    }
    feature = "g431" => {
        pac!(stm32g431, "stm32g431");
    }
    feature = "g441" => {
        pac!(stm32g441, "stm32g441");
    }
    feature = "g471" => {
        pac!(stm32g471, "stm32g471");
    }
    feature = "g473" => {
        pac!(stm32g473, "stm32g473");
    }
    feature = "g474" => {
        pac!(stm32g474, "stm32g474");
    }
    feature = "g483" => {
        pac!(stm32g483, "stm32g483");
    }
    feature = "g484" => {
        pac!(stm32g484, "stm32g484");
    }
    feature = "g491" => {
        pac!(stm32g491, "stm32g491");
    }
    feature = "g4a1" => {
        pac!(stm32g4a1, "stm32g4a1");
    }
    feature = "h723" => {
        pac!(stm32h723, "stm32h723");
    }
    feature = "h725" => {
        pac!(stm32h725, "stm32h725");
    }
    feature = "h730" => {
        pac!(stm32h730, "stm32h730");
    }
    feature = "h733" => {
        pac!(stm32h733, "stm32h733");
    }
    feature = "h735" => {
        pac!(stm32h735, "stm32h735");
    }
    feature = "h742" => {
        pac!(stm32h742, "stm32h742");
    }
    feature = "h743" => {
        pac!(stm32h743, "stm32h743");
    }
    feature = "h743v" => {
        pac!(stm32h743v, "stm32h743v");
    }
    feature = "h745" => {
        pac!(stm32h745cm4, "stm32h745cm4");
    }
    feature = "h745cm7" => {
        pac!(stm32h745cm7, "stm32h745cm7");
    }
    feature = "h747" => {
        pac!(stm32h747cm4, "stm32h747cm4");
    }
    feature = "h747cm7" => {
        pac!(stm32h747cm7, "stm32h747cm7");
    }
    feature = "h750" => {
        pac!(stm32h750, "stm32h750");
    }
    feature = "h753" => {
        pac!(stm32h753, "stm32h753");
    }
    feature = "h753v" => {
        pac!(stm32h753, "stm32h753");
    }
    feature = "h755" => {
        pac!(stm32h755cm4, "stm32h755cm4");
    }
    feature = "h755cm7" => {
        pac!(stm32h755cm7, "stm32h755cm7");
    }
    feature = "h757" => {
        pac!(stm32h757cm4, "stm32h757cm4");
    }
    feature = "h757cm7" => {
        pac!(stm32h757cm7, "stm32h757cm7");
    }
    feature = "h7a3" => {
        pac!(stm32h7a3, "stm32h7a3");
    }
    feature = "h7b0" => {
        pac!(stm32h7b0, "stm32h7b0");
    }
    feature = "h7b3" => {
        pac!(stm32h7b3, "stm32h7b3");
    }
    feature = "h7r" => {
        pac!(stm32h7r, "stm32h7r");
    }
    feature = "h7s" => {
        pac!(stm32h7s, "stm32h7s");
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
