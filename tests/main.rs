macro_rules! args_eq {
    ($l:expr, $r:expr) => {
        assert_eq!(format!("{}", $l), format!("{}", $r))
    };
}

#[test]
fn compatibility() {
    let foo = "abc";
    args_eq!(fancy_fmt::format_args!("{foo}"), std::format_args!("{foo}"));
    args_eq!(
        fancy_fmt::format_args!("{foo }"),
        std::format_args!("{foo }")
    );
    args_eq!(
        fancy_fmt::format_args!("{foo:?}"),
        std::format_args!("{foo:?}")
    );
    args_eq!(
        fancy_fmt::format_args!("{foo:? }"),
        std::format_args!("{foo:? }")
    );
    args_eq!(
        fancy_fmt::format_args!("{a}", a = foo),
        std::format_args!("{a}", a = foo)
    );
    args_eq!(
        fancy_fmt::format_args!("{}", foo),
        std::format_args!("{}", foo)
    );
    args_eq!(
        fancy_fmt::format_args!("{}", foo,),
        std::format_args!("{}", foo,)
    );
    args_eq!(
        fancy_fmt::format_args!("{}{0}", foo),
        std::format_args!("{}{0}", foo)
    );
    args_eq!(
        fancy_fmt::format_args!("{1}{}", foo, 1),
        std::format_args!("{1}{}", foo, 1)
    );
}

#[test]
fn new_things() {
    let foo = || "foo";
    let bar = "bar";

    // function call
    args_eq!(
        fancy_fmt::format_args!("{foo()}"),
        std::format_args!("{}", foo())
    );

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
    // TODO:
    // args_eq!(
    //     fancy_fmt::format_args!("{String::from(\"foo\")}"),
    //     std::format_args!("{}", String::from("foo"))
    // );

    // TODO:
    // full expression
    // args_eq!(
    //     fancy_fmt::format_args!("{({let baz = \"baz\"; baz})}"),
    //     std::format_args!(
    //         "{}",
    //         ({
    //             let baz = "baz";
    //             baz
    //         })
    //     )
    // );
    // args_eq!(
    //     fancy_fmt::format_args!("{({let baz = \"baz\"; baz}):?}"),
    //     std::format_args!("{}", {
    //         let baz = "baz";
    //         baz
    //     })
    // );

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
