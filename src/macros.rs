//! Internal macros.

/// Ensures the client is logged in, otherwise returns [`crate::Error::NotLoggedIn`]
/// naming the *calling method*.
///
/// The method name is derived at compile time from `type_name`, so it can never
/// drift out of sync with the function and there's no string literal to repeat.
///
/// Use inside an `async fn` on [`crate::Client`] that returns a `Result`:
///
/// ```ignore
/// pub async fn get_dividends(&self) -> Result<Vec<Dividend>> {
///     require_login!(self);
///     // ...
/// }
/// ```
macro_rules! require_login {
    ($self:ident) => {{
        fn __f() {}
        fn __type_name_of<T>(_: T) -> &'static str {
            ::core::any::type_name::<T>()
        }
        // Inside an async fn this looks like
        // "robinhood_rs::api::account::<impl Client>::get_dividends::{{closure}}::__f".
        // Strip the trailing "::__f" and any "::{{closure}}" segments, then take
        // the last path component (the method name).
        let mut __name = __type_name_of(__f);
        __name = __name.strip_suffix("::__f").unwrap_or(__name);
        while let Some(__stripped) = __name.strip_suffix("::{{closure}}") {
            __name = __stripped;
        }
        let __name = match __name.rfind("::") {
            Some(__idx) => &__name[__idx + 2..],
            None => __name,
        };
        $self.require_login(__name).await?
    }};
}
