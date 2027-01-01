
use crate::Sealed;
use crate::macros::{impl_read, impl_reg, impl_write, wrap_r, wrap_w, cfg_if};
use crate::pac_crate::{R, Readable, Reg, RegisterSpec, Resettable, W, Writable};

use crate::pac::gpioa;

pub trait GpioRB: Sealed {
    type MODERrs: reg::ModerR + reg::ModerW;
    fn moder(&self) -> &Reg<Self::MODERrs>;
    fn otyper(&self) -> &gpioa::OTYPER;
    type OSPEEDRrs: reg::OspeedrR + reg::OspeedrW;
    fn ospeedr(&self) -> &Reg<Self::OSPEEDRrs>;
    type PUPDRrs: reg::PupdrR + reg::PupdrW;
    fn pupdr(&self) -> &Reg<Self::PUPDRrs>;
    fn idr(&self) -> &gpioa::IDR;
    fn odr(&self) -> &gpioa::ODR;
    fn bsrr(&self) -> &gpioa::BSRR;
    fn afrl(&self) -> &gpioa::AFRL;
    fn afrh(&self) -> &gpioa::AFRH;
}

wrap_r! {
    pub trait ModerR {
        fn moder(&self, n: u8) -> gpioa::moder::MODER_R;
        [moder0: 0]
        [moder2: 2]
        [moder3: 3]
        [moder4: 4]
        [moder5: 5]
        [moder6: 6]
        [moder7: 7]
        [moder8: 8]
        [moder9: 9]
        [moder10: 10]
        [moder11: 11]
        [moder12: 12]
        [moder13: 13]
        [moder14: 14]
        [moder15: 15]
    }
}
wrap_w! {
    pub trait ModerW {
        fn moder(&mut self, n: u8) -> gpioa::moder::MODER_W<'_, REG>;
        [moder0: 0]
        [moder2: 2]
        [moder3: 3]
        [moder4: 4]
        [moder5: 5]
        [moder6: 6]
        [moder7: 7]
        [moder8: 8]
        [moder9: 9]
        [moder10: 10]
        [moder11: 11]
        [moder12: 12]
        [moder13: 13]
        [moder14: 14]
        [moder15: 15]
    }
}

wrap_r! {
    pub trait OspeedrR {
        fn ospeedr(&self, n: u8) -> gpioa::ospeedr::OSPEEDR_R;
        [ospeedr0: 0]
        [ospeedr2: 2]
        [ospeedr3: 3]
        [ospeedr4: 4]
        [ospeedr5: 5]
        [ospeedr6: 6]
        [ospeedr7: 7]
        [ospeedr8: 8]
        [ospeedr9: 9]
        [ospeedr10: 10]
        [ospeedr11: 11]
        [ospeedr12: 12]
        [ospeedr13: 13]
        [ospeedr14: 14]
        [ospeedr15: 15]
    }
}
wrap_w! {
    pub trait OspeedrW {
        fn ospeedr(&mut self, n: u8) -> gpioa::ospeedr::OSPEEDR_W<'_, REG>;
        [ospeedr0: 0]
        [ospeedr2: 2]
        [ospeedr3: 3]
        [ospeedr4: 4]
        [ospeedr5: 5]
        [ospeedr6: 6]
        [ospeedr7: 7]
        [ospeedr8: 8]
        [ospeedr9: 9]
        [ospeedr10: 10]
        [ospeedr11: 11]
        [ospeedr12: 12]
        [ospeedr13: 13]
        [ospeedr14: 14]
        [ospeedr15: 15]
    }
}

wrap_r! {
    pub trait PupdrR {
        fn pupdr(&self, n: u8) -> gpioa::pupdr::PUPDR_R;
        [pupdr0: 0]
        [pupdr2: 2]
        [pupdr3: 3]
        [pupdr4: 4]
        [pupdr5: 5]
        [pupdr6: 6]
        [pupdr7: 7]
        [pupdr8: 8]
        [pupdr9: 9]
        [pupdr10: 10]
        [pupdr11: 11]
        [pupdr12: 12]
        [pupdr13: 13]
        [pupdr14: 14]
        [pupdr15: 15]
    }
}
wrap_w! {
    pub trait PupdrW {
        fn pupdr(&mut self, n: u8) -> gpioa::pupdr::PUPDR_W<'_, REG>;
        [pupdr0: 0]
        [pupdr2: 2]
        [pupdr3: 3]
        [pupdr4: 4]
        [pupdr5: 5]
        [pupdr6: 6]
        [pupdr7: 7]
        [pupdr8: 8]
        [pupdr9: 9]
        [pupdr10: 10]
        [pupdr11: 11]
        [pupdr12: 12]
        [pupdr13: 13]
        [pupdr14: 14]
        [pupdr15: 15]
    }
}

mod reg {
    use super::*;

    pub trait ModerR: RegisterSpec<Ux = u32> + Readable + Sized {
        fn moder(r: &R<Self>, n: u8) -> gpioa::moder::MODER_R;
    }
    pub trait ModerW: RegisterSpec<Ux = u32> + Writable + Resettable + Sized {
        fn moder(w: &mut W<Self>, n: u8) -> gpioa::moder::MODER_W<'_, Self>;
    }

    pub trait OspeedrR: RegisterSpec<Ux = u32> + Readable + Sized {
        fn ospeedr(r: &R<Self>, n: u8) -> gpioa::ospeedr::OSPEEDR_R;
    }
    pub trait OspeedrW: RegisterSpec<Ux = u32> + Writable + Resettable + Sized {
        fn ospeedr(w: &mut W<Self>, n: u8) -> gpioa::ospeedr::OSPEEDR_W<'_, Self>;
    }

    pub trait PupdrR: RegisterSpec<Ux = u32> + Readable + Sized {
        fn pupdr(r: &R<Self>, n: u8) -> gpioa::pupdr::PUPDR_R;
    }
    pub trait PupdrW: RegisterSpec<Ux = u32> + Writable + Resettable + Sized {
        fn pupdr(w: &mut W<Self>, n: u8) -> gpioa::pupdr::PUPDR_W<'_, Self>;
    }
}

macro_rules! impl_ext {
    ($gpio:tt) => {
        impl Sealed for $gpio::RegisterBlock {}
        impl GpioRB for $gpio::RegisterBlock {
            type MODERrs = $gpio::moder::MODERrs;
            type OSPEEDRrs = $gpio::ospeedr::OSPEEDRrs;
            type PUPDRrs = $gpio::pupdr::PUPDRrs;
            impl_reg! {
                moder -> &Reg<Self::MODERrs>;
                otyper -> &gpioa::OTYPER;
                ospeedr -> &Reg<Self::OSPEEDRrs>;
                pupdr -> &Reg<Self::PUPDRrs>;
                idr -> &gpioa::IDR;
                odr -> &gpioa::ODR;
                bsrr -> &gpioa::BSRR;
                afrl -> &gpioa::AFRL;
                afrh -> &gpioa::AFRH;
            }
        }
        impl reg::ModerR for $gpio::moder::MODERrs {
            impl_read! {
                moder: n -> gpioa::moder::MODER_R;
            }
        }
        impl reg::ModerW for $gpio::moder::MODERrs {
            impl_write! {
                moder: n -> gpioa::moder::MODER_W<'_, Self>;
            }
        }
        impl reg::OspeedrR for $gpio::ospeedr::OSPEEDRrs {
            impl_read! {
                ospeedr: n -> gpioa::ospeedr::OSPEEDR_R;
            }
        }
        impl reg::OspeedrW for $gpio::ospeedr::OSPEEDRrs {
            impl_write! {
                ospeedr: n -> gpioa::ospeedr::OSPEEDR_W<'_, Self>;
            }
        }
        impl reg::PupdrR for $gpio::pupdr::PUPDRrs {
            impl_read! {
                pupdr: n -> gpioa::pupdr::PUPDR_R;
            }
        }
        impl reg::PupdrW for $gpio::pupdr::PUPDRrs {
            impl_write! {
                pupdr: n -> gpioa::pupdr::PUPDR_W<'_, Self>;
            }
        }
    };
}

impl_ext!(gpioa);
cfg_if! {any(
    feature = "f2",
    feature = "f3",
    feature = "f4",
    feature = "f7",
    feature = "g4",
    feature = "h7",
) => {
    use crate::pac::gpiob;
    impl_ext!(gpiob);
}}
cfg_if! {any(
    feature = "f3",
    feature = "g4",
    feature = "h7",
) => {
    use crate::pac::gpioc;
    impl_ext!(gpioc);
}}
cfg_if! {any(
    feature = "f373",
    feature = "f745",
    feature = "f746",
    feature = "f750",
    feature = "f756",
    feature = "f765",
    feature = "f767",
    feature = "f769",
    feature = "f777",
    feature = "f778",
    feature = "f779",
) => {
    use crate::pac::gpiod;
    impl_ext!(gpiod);
}}
cfg_if! {any(
    feature = "f0",
    feature = "f413",
    feature = "f423",
) => {
    use crate::pac::gpiof;
    impl_ext!(gpiof);
}}
cfg_if! {any(
    feature = "f401",
    feature = "f410",
    feature = "f411",
    feature = "f412",
    feature = "f446",
    feature = "f722",
    feature = "f723",
    feature = "f730",
    feature = "f732",
    feature = "f733",
) => {
    use crate::pac::gpioh;
    impl_ext!(gpioh);
}}
cfg_if! {any(
    feature = "f2",
    feature = "f405",
    feature = "f407",
    feature = "f415",
    feature = "f417",
    feature = "f427",
    feature = "f437",
) => {
    use crate::pac::gpioi;
    impl_ext!(gpioi);
}}
cfg_if! {any(
    feature = "h723",
    feature = "h725",
    feature = "h730",
    feature = "h733",
    feature = "h735",
) => {
    use crate::pac::gpioj;
    impl_ext!(gpioj);
}}

cfg_if! {any(
    feature = "f429",
    feature = "f469",
    feature = "h723",
    feature = "h725",
    feature = "h730",
    feature = "h733",
    feature = "h735",
) => {
    use crate::pac::gpiok;
    impl_ext!(gpiok);
}}
