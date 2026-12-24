use extendr_api::prelude::*;

use heck_case::{
  ToKebabCase, ToLowerCamelCase, ToPascalCase,
  ToSnakeCase, ToSnekCase, ToTitleCase, ToTrainCase, ToUpperCamelCase,
  ToShoutyKebabCase, ToShoutySnakeCase
};

// `rs_to_*()` are internal. The exported functions in R/case.R call them after
// making sure that the text is UTF-8, which is what `Rstr` assumes.
macro_rules! make_heckin_fn {
  ($fn_name:ident, $method:ident) => {
    #[extendr]
    fn $fn_name(x: Strings) -> Strings {
      x.into_iter()
      .map(|xi| match xi.is_na() {
        true => Rstr::na(),
        false => Rstr::from(AsRef::<str>::as_ref(&xi).$method()),
      })
      .collect::<Strings>()
    }
  };
}

make_heckin_fn!(rs_to_kebab_case, to_kebab_case);
make_heckin_fn!(rs_to_lower_camel_case, to_lower_camel_case);
make_heckin_fn!(rs_to_upper_camel_case, to_upper_camel_case);
make_heckin_fn!(rs_to_pascal_case, to_pascal_case);
make_heckin_fn!(rs_to_snake_case, to_snake_case);
make_heckin_fn!(rs_to_snek_case, to_snek_case);
make_heckin_fn!(rs_to_title_case, to_title_case);
make_heckin_fn!(rs_to_train_case, to_train_case);
make_heckin_fn!(rs_to_shouty_kebab_case, to_shouty_kebab_case);
make_heckin_fn!(rs_to_shouty_snake_case, to_shouty_snake_case);

extendr_module! {
  mod heck;
  fn rs_to_kebab_case;
  fn rs_to_lower_camel_case;
  fn rs_to_upper_camel_case;
  fn rs_to_pascal_case;
  fn rs_to_snake_case;
  fn rs_to_snek_case;
  fn rs_to_title_case;
  fn rs_to_train_case;
  fn rs_to_shouty_kebab_case;
  fn rs_to_shouty_snake_case;
}
