use serde::Serialize;
use std::borrow::Cow;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    code: &'static str,
    message: Cow<'static, str>,
    data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            code: "OK",
            message: Cow::Borrowed("정상적으로 처리되었습니다."),
            data: Some(data),
        }
    }

    pub fn message(mut self, message: impl Into<Cow<'static, str>>) -> Self {
        self.message = message.into();
        self
    }

    // pub fn data<U>(self, data: U) -> ApiResponse<U> {
    //     ApiResponse {
    //         code: self.code,
    //         message: self.message,
    //         data: Some(data),
    //     }
    // }
}

impl ApiResponse<()> {
    pub fn fail(code: &'static str) -> Self {
        Self {
            code,
            message: Cow::Borrowed("처리 중 오류가 발생했습니다."),
            data: None,
        }
    }
}
