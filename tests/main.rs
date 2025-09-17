macro_rules! args_eq {
    ($l:expr, $r:expr) => {
        assert_eq!(format!("{}", $l), format!("{}", $r))
    };
}

macro_rules! test_compatibility {
    ($($arg:tt)*) => {
        args_eq!(fancy_fmt::format_args!($($arg)*), std::format_args!($($arg)*))
    };
}

#[test]
fn compatibility() {
    let foo = "abc";
    test_compatibility!("{foo}");
    test_compatibility!("{foo }");
    test_compatibility!("{foo:?}");
    test_compatibility!("{foo:? }");
    test_compatibility!("{a}", a = foo);
    test_compatibility!("{}", foo);
    test_compatibility!("{}", foo,);
    test_compatibility!("{}{0}", foo);
    test_compatibility!("{1}{}", foo, 1);
}

// TODO: this macro breaks the format_args macro
#[allow(unused_macros)]
macro_rules! test_new {
    (($($x:tt)*), ($($y:tt)*)) => {
        args_eq!(fancy_fmt::format_args!($($x)*), std::format_args!($($y)*))
    };
}

#[test]
fn new_things() {
    let foo = || "foo";
    let bar = "bar";

    // function call
    // test_new!(("{foo()}"), ("{}", foo()));
    args_eq!(fancy_fmt::format_args!("{foo()}"),std::format_args!("{}",foo()));

    // function call and move parameters
    args_eq!(
        fancy_fmt::format_args!("{foo()}{0}", bar),
        std::format_args!("{}{1}", foo(), bar)
    );
    args_eq!(
        fancy_fmt::format_args!("{foo()}{}", bar),
        std::format_args!("{}{}", foo(), bar)
    );
    let id = |x| x;
    args_eq!(
        fancy_fmt::format_args!("{id(\"hi\")}"),
        std::format_args!("{}", id("hi"))
    );
    args_eq!(
        fancy_fmt::format_args!("{(String::from(\"foo\"))}"),
        std::format_args!("{}", String::from("foo"))
    );
    args_eq!(
        fancy_fmt::format_args!("{\"foo\".to_owned()}"),
        std::format_args!("{}", "foo".to_owned())
    );

    // full expression
    args_eq!(
        fancy_fmt::format_args!("{({let baz = \"baz\"; baz})}"),
        std::format_args!(
            "{}",
            ({
                let baz = "baz";
                baz
            })
        )
    );
    args_eq!(
        fancy_fmt::format_args!("{({let baz = \"baz\"; baz}):?}"),
        std::format_args!(
            "{:?}",
            ({
                let baz = "baz";
                baz
            })
        )
    );

    // field in struct
    struct S {
        a: i32,
    }
    let baz = S { a: 10 };
    args_eq!(
        fancy_fmt::format_args!("{baz.a}",),
        std::format_args!("{}", baz.a)
    );
    args_eq!(
        fancy_fmt::format_args!("{baz.a:?}",),
        std::format_args!("{}", baz.a)
    );

    // method call
    args_eq!(
        fancy_fmt::format_args!("{bar.to_owned().as_str()}",),
        std::format_args!("{}", bar.to_owned().as_str())
    );
}
