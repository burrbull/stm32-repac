#[allow(unused)]
macro_rules! wrap_r {
    (pub trait $TrR:ident {
        $(
            $(#[$attr:meta])*
            fn $f:ident(&self $(, $n:ident: $e:ty)?) -> $fr:path;
            $([$fi:ident: $i:literal])*
        )*
    }) => {
        pub trait $TrR {
            $(
                $(#[$attr])*
                fn $f(&self $(, $n: $e)?) -> $fr;
                $(
                    #[inline(always)]
                    fn $fi(&self) -> $fr {
                        self.$f($i)
                    }
                )*
            )*
        }
        impl<REG: reg::$TrR> $TrR for R<REG> {
            $(
                $(#[$attr])*
                #[inline(always)]
                fn $f(&self $(, $n: $e)?) -> $fr {
                    REG::$f(self $(, $n as u8)?)
                }
            )*
        }
    };
}
#[allow(unused)]
pub(crate) use wrap_r;

#[allow(unused)]
macro_rules! wrap_w {
    (pub trait $TrR:ident {
        $(
            $(#[$attr:meta])*
            fn $f:ident(&mut self $(, $n:ident: $e:ty)?) -> $fr:path;
            $([$fi:ident: $i:literal])*
        )*
    }) => {
        pub trait $TrR<REG: reg::$TrR> {
            $(
                $(#[$attr])*
                fn $f(&mut self $(, $n: $e)?) -> $fr;
                $(
                    #[inline(always)]
                    fn $fi(&mut self) -> $fr {
                        self.$f($i)
                    }
                )*
            )*
        }

        impl<REG: reg::$TrR> $TrR<REG> for W<REG> {
            $(
                $(#[$attr])*
                #[inline(always)]
                fn $f(&mut self $(, $n: $e)?) -> $fr {
                    REG::$f(self $(, $n as u8)?)
                }
            )*
        }
    };
}
#[allow(unused)]
pub(crate) use wrap_w;

#[allow(unused)]
macro_rules! impl_reg {
    ($( $(#[$attr:meta])* $r:ident $(: $n:ident)?  -> &$rty:path;)*) => {
        $(
            $(#[$attr])*
            #[inline(always)]
            fn $r(&self $(, $n: usize)?) -> &$rty {
                self.$r($($n)?)
            }
        )*
    };
}
#[allow(unused)]
pub(crate) use impl_reg;

#[allow(unused)]
macro_rules! impl_read {
    ($( $(#[$attr:meta])* $f:ident $(: $n:ident)? -> $fty:path;)*) => {
        $(
            $(#[$attr])*
            #[inline(always)]
            fn $f(r: &R<Self> $(, $n: u8)?) -> $fty {
                r.$f($($n)?)
            }
        )*
    };
}
#[allow(unused)]
pub(crate) use impl_read;

#[allow(unused)]
macro_rules! impl_write {
    ($( $(#[$attr:meta])* $f:ident $(: $n:ident)? -> $fty:path;)*) => {
        $(
            $(#[$attr])*
            #[inline(always)]
            fn $f(w: &mut W<Self> $(, $n: u8)?) -> $fty {
                w.$f($($n)?)
            }
        )*
    };
}
#[allow(unused)]
pub(crate) use impl_write;

#[allow(unused)]
macro_rules! cfg_if {
    ($($tt:tt)*) => {
        cfg_select!(
            $($tt)*
            _ => {}
        );
    };
}
#[allow(unused)]
pub(crate) use cfg_if;
