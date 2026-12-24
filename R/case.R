# Rust reads strings as UTF-8, whatever encoding R has marked them with. Convert
# them first, and stop if that isn't possible, or the result would be wrong.
as_utf8 <- function(x) {
  # Rust gives the error for these.
  if (!is.character(x)) return(x)
  x <- enc2utf8(x)
  if (!all(validUTF8(x))) {
    stop("`x` contains text that isn't valid UTF-8.", call. = FALSE)
  }
  x
}

#' @rdname caseconverter
#' @export
to_kebab_case <- function(x) rs_to_kebab_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_lower_camel_case <- function(x) rs_to_lower_camel_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_upper_camel_case <- function(x) rs_to_upper_camel_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_pascal_case <- function(x) rs_to_pascal_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_snake_case <- function(x) rs_to_snake_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_snek_case <- function(x) rs_to_snek_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_title_case <- function(x) rs_to_title_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_train_case <- function(x) rs_to_train_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_shouty_kebab_case <- function(x) rs_to_shouty_kebab_case(as_utf8(x))

#' @rdname caseconverter
#' @export
to_shouty_snake_case <- function(x) rs_to_shouty_snake_case(as_utf8(x))
