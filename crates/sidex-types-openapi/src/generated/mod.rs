/* GENERATED WITH SIDEX. DO NOT MODIFY! */

pub mod openapi {
    #![doc = "Types of the OpenAPI specification.\n"]
    #![allow(
        clippy::all,
        clippy::pedantic,
        clippy::nursery,
        clippy::cargo,
        dead_code
    )]
    #[doc = "A string that MAY use [CommonMark syntax](https://spec.commonmark.org/).\n"]
    #[derive(Clone, Debug)]
    pub struct Markdown(pub(crate) String);
    impl ::std::convert::From<Markdown> for String {
        fn from(wrapped: Markdown) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Markdown {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Markdown",
            ::sidex::shape::ShapeKind::Wrapper(::sidex::shape::shape_of::<String>),
        )
        .with_docs("A string that MAY use [CommonMark syntax](https://spec.commonmark.org/).\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for Markdown {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for Markdown {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(<String as ::sidex::Decode>::decode(decoder)?))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Markdown {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Markdown {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A string that MUST be an URL.\n"]
    #[derive(Clone, Debug)]
    pub struct Url(pub(crate) String);
    impl ::std::convert::From<Url> for String {
        fn from(wrapped: Url) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Url {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Url",
            ::sidex::shape::ShapeKind::Wrapper(::sidex::shape::shape_of::<String>),
        )
        .with_docs("A string that MUST be an URL.\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for Url {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for Url {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(<String as ::sidex::Decode>::decode(decoder)?))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Url {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Url {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A string that MUST be an email address.\n"]
    #[derive(Clone, Debug)]
    pub struct Email(pub(crate) String);
    impl ::std::convert::From<Email> for String {
        fn from(wrapped: Email) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Email {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Email",
            ::sidex::shape::ShapeKind::Wrapper(::sidex::shape::shape_of::<String>),
        )
        .with_docs("A string that MUST be an email address.\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for Email {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for Email {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(<String as ::sidex::Decode>::decode(decoder)?))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Email {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Email {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "Either a value of type `T` or a reference.\n\nObjects with a `$ref` are references. The case comes first because `T` may\nadmit any object.\n"]
    #[derive(Clone, Debug)]
    pub enum MaybeRef<T> {
        #[doc = "A reference.\n"]
        Reference(Reference),
        #[doc = "A value of type `T`.\n"]
        Value(T),
    }
    #[automatically_derived]
    impl<T: ::sidex::Shaped> ::sidex::Shaped for MaybeRef<T> {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::MaybeRef" , :: sidex :: shape :: ShapeKind :: Variant (:: sidex :: shape :: VariantShape :: new (& [:: sidex :: shape :: CaseShape :: new ("Reference" , :: std :: option :: Option :: Some (:: sidex :: shape :: shape_of :: < Reference >) ,) . with_docs ("A reference.\n") , :: sidex :: shape :: CaseShape :: new ("Value" , :: std :: option :: Option :: Some (:: sidex :: shape :: shape_of :: < T >) ,) . with_docs ("A value of type `T`.\n")]) . json_tagging (:: sidex :: formats :: json :: Tagging :: Implicit))) . with_docs ("Either a value of type `T` or a reference.\n\nObjects with a `$ref` are references. The case comes first because `T` may\nadmit any object.\n") . with_attrs (& [:: sidex :: shape :: Attr :: List { path : "json" , args : & [:: sidex :: shape :: Attr :: Assign { path : "tagged" , value : :: sidex :: shape :: AttrValue :: Path ("implicitly") }] }]) . with_args (& [:: sidex :: shape :: shape_of :: < T >]) ;
    }
    #[automatically_derived]
    impl<T: ::sidex::Shaped + ::sidex::Encode> ::sidex::Encode for MaybeRef<T> {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Variant(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl<T: ::sidex::Shaped + ::sidex::Encode> ::sidex::encode::VariantView for MaybeRef<T> {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn case(&self) -> usize {
            match *self {
                Self::Reference(_) => 0usize,
                Self::Value(_) => 1usize,
            }
        }
        fn payload(&self) -> ::std::option::Option<::sidex::View<'_>> {
            match self {
                Self::Reference(value) => {
                    ::std::option::Option::Some(::sidex::Encode::encode(value))
                }
                Self::Value(value) => ::std::option::Option::Some(::sidex::Encode::encode(value)),
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl<T: ::sidex::Shaped + ::sidex::Decode> ::sidex::Decode for MaybeRef<T> {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut out = ::std::option::Option::<Self>::None;
            decoder.variant(<Self as ::sidex::Shaped>::SHAPE, &mut |case, decoder| {
                out = ::std::option::Option::Some(match case {
                    0usize => Self::Reference(<Reference as ::sidex::Decode>::decode(decoder)?),
                    1usize => Self::Value(<T as ::sidex::Decode>::decode(decoder)?),
                    _ => {
                        return ::std::result::Result::Err(::sidex::DecodeError::new(
                            "unknown case",
                        ));
                    }
                });
                ::std::result::Result::Ok(())
            })?;
            out.ok_or_else(|| ::sidex::DecodeError::new("missing case"))
        }
    }
    #[automatically_derived]
    impl<T: ::sidex::Shaped + ::sidex::Encode> ::serde::Serialize for MaybeRef<T> {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de, T: ::sidex::Shaped + ::sidex::Decode> ::serde::Deserialize<'de> for MaybeRef<T> {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "An [OpenAPI Object](https://spec.openapis.org/oas/v3.1.0#openapi-object) (4.8.1).\n"]
    #[derive(Clone, Debug)]
    pub struct OpenApi {
        #[doc = ""]
        pub openapi: String,
        #[doc = ""]
        pub info: Info,
        #[doc = ""]
        pub json_schema_dialect: ::std::option::Option<String>,
        #[doc = ""]
        pub servers: ::std::option::Option<Vec<Server>>,
        #[doc = ""]
        pub paths: ::std::option::Option<Paths>,
        #[doc = ""]
        pub webhooks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<PathItem>>>,
        #[doc = ""]
        pub components: ::std::option::Option<Components>,
        #[doc = ""]
        pub security: ::std::option::Option<Vec<SecurityRequirement>>,
        #[doc = ""]
        pub tags: ::std::option::Option<Vec<Tag>>,
        #[doc = ""]
        pub external_docs: ::std::option::Option<ExternalDocumentation>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for OpenApi {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::OpenApi",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("openapi", ::sidex::shape::shape_of::<String>),
                ::sidex::shape::FieldShape::new("info", ::sidex::shape::shape_of::<Info>),
                ::sidex::shape::FieldShape::new(
                    "json_schema_dialect",
                    ::sidex::shape::shape_of::<String>,
                )
                .optional()
                .json_name("jsonSchemaDialect"),
                ::sidex::shape::FieldShape::new("servers", ::sidex::shape::shape_of::<Vec<Server>>)
                    .optional(),
                ::sidex::shape::FieldShape::new("paths", ::sidex::shape::shape_of::<Paths>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "webhooks",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, MaybeRef<PathItem>>>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "components",
                    ::sidex::shape::shape_of::<Components>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "security",
                    ::sidex::shape::shape_of::<Vec<SecurityRequirement>>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new("tags", ::sidex::shape::shape_of::<Vec<Tag>>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "external_docs",
                    ::sidex::shape::shape_of::<ExternalDocumentation>,
                )
                .optional()
                .json_name("externalDocs"),
            ])),
        )
        .with_docs(
            "An [OpenAPI Object](https://spec.openapis.org/oas/v3.1.0#openapi-object) (4.8.1).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for OpenApi {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for OpenApi {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.openapi)),
                1usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.info)),
                2usize => {
                    self.json_schema_dialect
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.servers
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.paths
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.webhooks
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.components
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                7usize => {
                    self.security
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                8usize => {
                    self.tags
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                9usize => {
                    self.external_docs
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for OpenApi {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<Info>::None;
            let mut __field_2 = ::std::option::Option::<String>::None;
            let mut __field_3 = ::std::option::Option::<Vec<Server>>::None;
            let mut __field_4 = ::std::option::Option::<Paths>::None;
            let mut __field_5 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<PathItem>>>::None;
            let mut __field_6 = ::std::option::Option::<Components>::None;
            let mut __field_7 = ::std::option::Option::<Vec<SecurityRequirement>>::None;
            let mut __field_8 = ::std::option::Option::<Vec<Tag>>::None;
            let mut __field_9 = ::std::option::Option::<ExternalDocumentation>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 =
                            ::std::option::Option::Some(<Info as ::sidex::Decode>::decode(decoder)?)
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(
                            <Vec<Server> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    4usize => {
                        __field_4 = ::std::option::Option::Some(<Paths as ::sidex::Decode>::decode(
                            decoder,
                        )?)
                    }
                    5usize => {
                        __field_5 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<PathItem>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    6usize => {
                        __field_6 = ::std::option::Option::Some(
                            <Components as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    7usize => {
                        __field_7 = ::std::option::Option::Some(
                            <Vec<SecurityRequirement> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    8usize => {
                        __field_8 = ::std::option::Option::Some(
                            <Vec<Tag> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    9usize => {
                        __field_9 = ::std::option::Option::Some(
                            <ExternalDocumentation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                openapi: __field_0
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `openapi`"))?,
                info: __field_1.ok_or_else(|| ::sidex::DecodeError::new("missing field `info`"))?,
                json_schema_dialect: __field_2,
                servers: __field_3,
                paths: __field_4,
                webhooks: __field_5,
                components: __field_6,
                security: __field_7,
                tags: __field_8,
                external_docs: __field_9,
            })
        }
    }
    impl OpenApi {
        #[doc = "Creates a new [`OpenApi`]."]
        pub fn new(openapi: impl ::std::convert::Into<String>, info: Info) -> Self {
            Self {
                openapi: openapi.into(),
                info: info,
                json_schema_dialect: ::std::default::Default::default(),
                servers: ::std::default::Default::default(),
                paths: ::std::default::Default::default(),
                webhooks: ::std::default::Default::default(),
                components: ::std::default::Default::default(),
                security: ::std::default::Default::default(),
                tags: ::std::default::Default::default(),
                external_docs: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `openapi`."]
        pub fn set_openapi(&mut self, openapi: impl ::std::convert::Into<String>) -> &mut Self {
            self.openapi = openapi.into();
            self
        }
        #[doc = "Sets the value of `openapi`."]
        pub fn with_openapi(mut self, openapi: impl ::std::convert::Into<String>) -> Self {
            self.openapi = openapi.into();
            self
        }
        #[doc = "Sets the value of `info`."]
        pub fn set_info(&mut self, info: Info) -> &mut Self {
            self.info = info;
            self
        }
        #[doc = "Sets the value of `info`."]
        pub fn with_info(mut self, info: Info) -> Self {
            self.info = info;
            self
        }
        #[doc = "Sets the value of `json_schema_dialect`."]
        pub fn set_json_schema_dialect(
            &mut self,
            json_schema_dialect: ::std::option::Option<String>,
        ) -> &mut Self {
            self.json_schema_dialect = json_schema_dialect;
            self
        }
        #[doc = "Sets the value of `json_schema_dialect`."]
        pub fn with_json_schema_dialect(
            mut self,
            json_schema_dialect: ::std::option::Option<String>,
        ) -> Self {
            self.json_schema_dialect = json_schema_dialect;
            self
        }
        #[doc = "Sets the value of `servers`."]
        pub fn set_servers(&mut self, servers: ::std::option::Option<Vec<Server>>) -> &mut Self {
            self.servers = servers;
            self
        }
        #[doc = "Sets the value of `servers`."]
        pub fn with_servers(mut self, servers: ::std::option::Option<Vec<Server>>) -> Self {
            self.servers = servers;
            self
        }
        #[doc = "Sets the value of `paths`."]
        pub fn set_paths(&mut self, paths: ::std::option::Option<Paths>) -> &mut Self {
            self.paths = paths;
            self
        }
        #[doc = "Sets the value of `paths`."]
        pub fn with_paths(mut self, paths: ::std::option::Option<Paths>) -> Self {
            self.paths = paths;
            self
        }
        #[doc = "Sets the value of `webhooks`."]
        pub fn set_webhooks(
            &mut self,
            webhooks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<PathItem>>>,
        ) -> &mut Self {
            self.webhooks = webhooks;
            self
        }
        #[doc = "Sets the value of `webhooks`."]
        pub fn with_webhooks(
            mut self,
            webhooks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<PathItem>>>,
        ) -> Self {
            self.webhooks = webhooks;
            self
        }
        #[doc = "Sets the value of `components`."]
        pub fn set_components(
            &mut self,
            components: ::std::option::Option<Components>,
        ) -> &mut Self {
            self.components = components;
            self
        }
        #[doc = "Sets the value of `components`."]
        pub fn with_components(mut self, components: ::std::option::Option<Components>) -> Self {
            self.components = components;
            self
        }
        #[doc = "Sets the value of `security`."]
        pub fn set_security(
            &mut self,
            security: ::std::option::Option<Vec<SecurityRequirement>>,
        ) -> &mut Self {
            self.security = security;
            self
        }
        #[doc = "Sets the value of `security`."]
        pub fn with_security(
            mut self,
            security: ::std::option::Option<Vec<SecurityRequirement>>,
        ) -> Self {
            self.security = security;
            self
        }
        #[doc = "Sets the value of `tags`."]
        pub fn set_tags(&mut self, tags: ::std::option::Option<Vec<Tag>>) -> &mut Self {
            self.tags = tags;
            self
        }
        #[doc = "Sets the value of `tags`."]
        pub fn with_tags(mut self, tags: ::std::option::Option<Vec<Tag>>) -> Self {
            self.tags = tags;
            self
        }
        #[doc = "Sets the value of `external_docs`."]
        pub fn set_external_docs(
            &mut self,
            external_docs: ::std::option::Option<ExternalDocumentation>,
        ) -> &mut Self {
            self.external_docs = external_docs;
            self
        }
        #[doc = "Sets the value of `external_docs`."]
        pub fn with_external_docs(
            mut self,
            external_docs: ::std::option::Option<ExternalDocumentation>,
        ) -> Self {
            self.external_docs = external_docs;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for OpenApi {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for OpenApi {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "An [Info Object](https://spec.openapis.org/oas/v3.1.0#info-object) (4.8.2).\n"]
    #[derive(Clone, Debug)]
    pub struct Info {
        #[doc = ""]
        pub title: String,
        #[doc = ""]
        pub version: String,
        #[doc = ""]
        pub summary: ::std::option::Option<String>,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub terms_of_service: ::std::option::Option<Url>,
        #[doc = ""]
        pub contact: ::std::option::Option<Contact>,
        #[doc = ""]
        pub license: ::std::option::Option<License>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Info {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Info",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("title", ::sidex::shape::shape_of::<String>),
                ::sidex::shape::FieldShape::new("version", ::sidex::shape::shape_of::<String>),
                ::sidex::shape::FieldShape::new("summary", ::sidex::shape::shape_of::<String>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "description",
                    ::sidex::shape::shape_of::<Markdown>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "terms_of_service",
                    ::sidex::shape::shape_of::<Url>,
                )
                .optional()
                .json_name("termsOfService"),
                ::sidex::shape::FieldShape::new("contact", ::sidex::shape::shape_of::<Contact>)
                    .optional(),
                ::sidex::shape::FieldShape::new("license", ::sidex::shape::shape_of::<License>)
                    .optional(),
            ])),
        )
        .with_docs("An [Info Object](https://spec.openapis.org/oas/v3.1.0#info-object) (4.8.2).\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for Info {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Info {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.title)),
                1usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.version)),
                2usize => {
                    self.summary
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.terms_of_service
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.contact
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.license
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Info {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<String>::None;
            let mut __field_2 = ::std::option::Option::<String>::None;
            let mut __field_3 = ::std::option::Option::<Markdown>::None;
            let mut __field_4 = ::std::option::Option::<Url>::None;
            let mut __field_5 = ::std::option::Option::<Contact>::None;
            let mut __field_6 = ::std::option::Option::<License>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    4usize => {
                        __field_4 =
                            ::std::option::Option::Some(<Url as ::sidex::Decode>::decode(decoder)?)
                    }
                    5usize => {
                        __field_5 = ::std::option::Option::Some(
                            <Contact as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    6usize => {
                        __field_6 = ::std::option::Option::Some(
                            <License as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                title: __field_0
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `title`"))?,
                version: __field_1
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `version`"))?,
                summary: __field_2,
                description: __field_3,
                terms_of_service: __field_4,
                contact: __field_5,
                license: __field_6,
            })
        }
    }
    impl Info {
        #[doc = "Creates a new [`Info`]."]
        pub fn new(
            title: impl ::std::convert::Into<String>,
            version: impl ::std::convert::Into<String>,
        ) -> Self {
            Self {
                title: title.into(),
                version: version.into(),
                summary: ::std::default::Default::default(),
                description: ::std::default::Default::default(),
                terms_of_service: ::std::default::Default::default(),
                contact: ::std::default::Default::default(),
                license: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `title`."]
        pub fn set_title(&mut self, title: impl ::std::convert::Into<String>) -> &mut Self {
            self.title = title.into();
            self
        }
        #[doc = "Sets the value of `title`."]
        pub fn with_title(mut self, title: impl ::std::convert::Into<String>) -> Self {
            self.title = title.into();
            self
        }
        #[doc = "Sets the value of `version`."]
        pub fn set_version(&mut self, version: impl ::std::convert::Into<String>) -> &mut Self {
            self.version = version.into();
            self
        }
        #[doc = "Sets the value of `version`."]
        pub fn with_version(mut self, version: impl ::std::convert::Into<String>) -> Self {
            self.version = version.into();
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn set_summary(&mut self, summary: ::std::option::Option<String>) -> &mut Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn with_summary(mut self, summary: ::std::option::Option<String>) -> Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `terms_of_service`."]
        pub fn set_terms_of_service(
            &mut self,
            terms_of_service: ::std::option::Option<Url>,
        ) -> &mut Self {
            self.terms_of_service = terms_of_service;
            self
        }
        #[doc = "Sets the value of `terms_of_service`."]
        pub fn with_terms_of_service(
            mut self,
            terms_of_service: ::std::option::Option<Url>,
        ) -> Self {
            self.terms_of_service = terms_of_service;
            self
        }
        #[doc = "Sets the value of `contact`."]
        pub fn set_contact(&mut self, contact: ::std::option::Option<Contact>) -> &mut Self {
            self.contact = contact;
            self
        }
        #[doc = "Sets the value of `contact`."]
        pub fn with_contact(mut self, contact: ::std::option::Option<Contact>) -> Self {
            self.contact = contact;
            self
        }
        #[doc = "Sets the value of `license`."]
        pub fn set_license(&mut self, license: ::std::option::Option<License>) -> &mut Self {
            self.license = license;
            self
        }
        #[doc = "Sets the value of `license`."]
        pub fn with_license(mut self, license: ::std::option::Option<License>) -> Self {
            self.license = license;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Info {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Info {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Contact Object](https://spec.openapis.org/oas/v3.1.0#contact-object) (4.8.3).\n"]
    #[derive(Clone, Debug)]
    pub struct Contact {
        #[doc = ""]
        pub name: ::std::option::Option<String>,
        #[doc = ""]
        pub url: ::std::option::Option<Url>,
        #[doc = ""]
        pub email: ::std::option::Option<Email>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Contact {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Contact",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("name", ::sidex::shape::shape_of::<String>)
                    .optional(),
                ::sidex::shape::FieldShape::new("url", ::sidex::shape::shape_of::<Url>).optional(),
                ::sidex::shape::FieldShape::new("email", ::sidex::shape::shape_of::<Email>)
                    .optional(),
            ])),
        )
        .with_docs(
            "A [Contact Object](https://spec.openapis.org/oas/v3.1.0#contact-object) (4.8.3).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for Contact {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Contact {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.name
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.url
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.email
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Contact {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<Url>::None;
            let mut __field_2 = ::std::option::Option::<Email>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 =
                            ::std::option::Option::Some(<Url as ::sidex::Decode>::decode(decoder)?)
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(<Email as ::sidex::Decode>::decode(
                            decoder,
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                name: __field_0,
                url: __field_1,
                email: __field_2,
            })
        }
    }
    impl Contact {
        #[doc = "Creates a new [`Contact`]."]
        pub fn new() -> Self {
            Self {
                name: ::std::default::Default::default(),
                url: ::std::default::Default::default(),
                email: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `name`."]
        pub fn set_name(&mut self, name: ::std::option::Option<String>) -> &mut Self {
            self.name = name;
            self
        }
        #[doc = "Sets the value of `name`."]
        pub fn with_name(mut self, name: ::std::option::Option<String>) -> Self {
            self.name = name;
            self
        }
        #[doc = "Sets the value of `url`."]
        pub fn set_url(&mut self, url: ::std::option::Option<Url>) -> &mut Self {
            self.url = url;
            self
        }
        #[doc = "Sets the value of `url`."]
        pub fn with_url(mut self, url: ::std::option::Option<Url>) -> Self {
            self.url = url;
            self
        }
        #[doc = "Sets the value of `email`."]
        pub fn set_email(&mut self, email: ::std::option::Option<Email>) -> &mut Self {
            self.email = email;
            self
        }
        #[doc = "Sets the value of `email`."]
        pub fn with_email(mut self, email: ::std::option::Option<Email>) -> Self {
            self.email = email;
            self
        }
    }
    impl ::std::default::Default for Contact {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Contact {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Contact {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [License Object](https://spec.openapis.org/oas/v3.1.0#license-object) (4.8.4).\n"]
    #[derive(Clone, Debug)]
    pub struct License {
        #[doc = ""]
        pub name: String,
        #[doc = ""]
        pub identifier: ::std::option::Option<String>,
        #[doc = ""]
        pub url: ::std::option::Option<Url>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for License {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::License",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("name", ::sidex::shape::shape_of::<String>),
                ::sidex::shape::FieldShape::new("identifier", ::sidex::shape::shape_of::<String>)
                    .optional(),
                ::sidex::shape::FieldShape::new("url", ::sidex::shape::shape_of::<Url>).optional(),
            ])),
        )
        .with_docs(
            "A [License Object](https://spec.openapis.org/oas/v3.1.0#license-object) (4.8.4).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for License {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for License {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.name)),
                1usize => {
                    self.identifier
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.url
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for License {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<String>::None;
            let mut __field_2 = ::std::option::Option::<Url>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 =
                            ::std::option::Option::Some(<Url as ::sidex::Decode>::decode(decoder)?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                name: __field_0.ok_or_else(|| ::sidex::DecodeError::new("missing field `name`"))?,
                identifier: __field_1,
                url: __field_2,
            })
        }
    }
    impl License {
        #[doc = "Creates a new [`License`]."]
        pub fn new(name: impl ::std::convert::Into<String>) -> Self {
            Self {
                name: name.into(),
                identifier: ::std::default::Default::default(),
                url: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `name`."]
        pub fn set_name(&mut self, name: impl ::std::convert::Into<String>) -> &mut Self {
            self.name = name.into();
            self
        }
        #[doc = "Sets the value of `name`."]
        pub fn with_name(mut self, name: impl ::std::convert::Into<String>) -> Self {
            self.name = name.into();
            self
        }
        #[doc = "Sets the value of `identifier`."]
        pub fn set_identifier(&mut self, identifier: ::std::option::Option<String>) -> &mut Self {
            self.identifier = identifier;
            self
        }
        #[doc = "Sets the value of `identifier`."]
        pub fn with_identifier(mut self, identifier: ::std::option::Option<String>) -> Self {
            self.identifier = identifier;
            self
        }
        #[doc = "Sets the value of `url`."]
        pub fn set_url(&mut self, url: ::std::option::Option<Url>) -> &mut Self {
            self.url = url;
            self
        }
        #[doc = "Sets the value of `url`."]
        pub fn with_url(mut self, url: ::std::option::Option<Url>) -> Self {
            self.url = url;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for License {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for License {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Server Object](https://spec.openapis.org/oas/v3.1.0#server-object) (4.8.5).\n"]
    #[derive(Clone, Debug)]
    pub struct Server {
        #[doc = ""]
        pub url: Url,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub variables: ::std::option::Option<::sidex::types::Map<String, ServerVariable>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Server {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Server",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("url", ::sidex::shape::shape_of::<Url>),
                ::sidex::shape::FieldShape::new(
                    "description",
                    ::sidex::shape::shape_of::<Markdown>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "variables",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, ServerVariable>>,
                )
                .optional(),
            ])),
        )
        .with_docs(
            "A [Server Object](https://spec.openapis.org/oas/v3.1.0#server-object) (4.8.5).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for Server {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Server {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.url)),
                1usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.variables
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Server {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<Url>::None;
            let mut __field_1 = ::std::option::Option::<Markdown>::None;
            let mut __field_2 =
                ::std::option::Option::<::sidex::types::Map<String, ServerVariable>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 =
                            ::std::option::Option::Some(<Url as ::sidex::Decode>::decode(decoder)?)
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            ServerVariable,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                url: __field_0.ok_or_else(|| ::sidex::DecodeError::new("missing field `url`"))?,
                description: __field_1,
                variables: __field_2,
            })
        }
    }
    impl Server {
        #[doc = "Creates a new [`Server`]."]
        pub fn new(url: Url) -> Self {
            Self {
                url: url,
                description: ::std::default::Default::default(),
                variables: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `url`."]
        pub fn set_url(&mut self, url: Url) -> &mut Self {
            self.url = url;
            self
        }
        #[doc = "Sets the value of `url`."]
        pub fn with_url(mut self, url: Url) -> Self {
            self.url = url;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `variables`."]
        pub fn set_variables(
            &mut self,
            variables: ::std::option::Option<::sidex::types::Map<String, ServerVariable>>,
        ) -> &mut Self {
            self.variables = variables;
            self
        }
        #[doc = "Sets the value of `variables`."]
        pub fn with_variables(
            mut self,
            variables: ::std::option::Option<::sidex::types::Map<String, ServerVariable>>,
        ) -> Self {
            self.variables = variables;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Server {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Server {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Server Variable Object](https://spec.openapis.org/oas/v3.1.0#server-variable-object) (4.8.6).\n"]
    #[derive(Clone, Debug)]
    pub struct ServerVariable {
        #[doc = ""]
        pub options: ::std::option::Option<Vec<String>>,
        #[doc = ""]
        pub default: String,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for ServerVariable {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::ServerVariable" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("options" , :: sidex :: shape :: shape_of :: < Vec < String , > > ,) . with_attrs (& [:: sidex :: shape :: Attr :: List { path : "json" , args : & [:: sidex :: shape :: Attr :: Assign { path : "name" , value : :: sidex :: shape :: AttrValue :: String ("enum") }] }]) . optional () . json_name ("enum") , :: sidex :: shape :: FieldShape :: new ("default" , :: sidex :: shape :: shape_of :: < String > ,) , :: sidex :: shape :: FieldShape :: new ("description" , :: sidex :: shape :: shape_of :: < Markdown > ,) . optional ()]))) . with_docs ("A [Server Variable Object](https://spec.openapis.org/oas/v3.1.0#server-variable-object) (4.8.6).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for ServerVariable {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for ServerVariable {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.options
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.default)),
                2usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for ServerVariable {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<Vec<String>>::None;
            let mut __field_1 = ::std::option::Option::<String>::None;
            let mut __field_2 = ::std::option::Option::<Markdown>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <Vec<String> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                options: __field_0,
                default: __field_1
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `default`"))?,
                description: __field_2,
            })
        }
    }
    impl ServerVariable {
        #[doc = "Creates a new [`ServerVariable`]."]
        pub fn new(default: impl ::std::convert::Into<String>) -> Self {
            Self {
                default: default.into(),
                options: ::std::default::Default::default(),
                description: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `options`."]
        pub fn set_options(&mut self, options: ::std::option::Option<Vec<String>>) -> &mut Self {
            self.options = options;
            self
        }
        #[doc = "Sets the value of `options`."]
        pub fn with_options(mut self, options: ::std::option::Option<Vec<String>>) -> Self {
            self.options = options;
            self
        }
        #[doc = "Sets the value of `default`."]
        pub fn set_default(&mut self, default: impl ::std::convert::Into<String>) -> &mut Self {
            self.default = default.into();
            self
        }
        #[doc = "Sets the value of `default`."]
        pub fn with_default(mut self, default: impl ::std::convert::Into<String>) -> Self {
            self.default = default.into();
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for ServerVariable {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for ServerVariable {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Components Object](https://spec.openapis.org/oas/v3.1.0#components-object) (4.8.7).\n"]
    #[derive(Clone, Debug)]
    pub struct Components {
        #[doc = ""]
        pub schemas:
            ::std::option::Option<::sidex::types::Map<String, crate::schema::SchemaObject>>,
        #[doc = ""]
        pub responses: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Response>>>,
        #[doc = ""]
        pub parameters: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Parameter>>>,
        #[doc = ""]
        pub examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        #[doc = ""]
        pub request_bodies:
            ::std::option::Option<::sidex::types::Map<String, MaybeRef<RequestBody>>>,
        #[doc = ""]
        pub headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        #[doc = ""]
        pub security_schemes:
            ::std::option::Option<::sidex::types::Map<String, MaybeRef<SecurityScheme>>>,
        #[doc = ""]
        pub links: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Link>>>,
        #[doc = ""]
        pub callbacks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Callback>>>,
        #[doc = ""]
        pub path_items: ::std::option::Option<::sidex::types::Map<String, MaybeRef<PathItem>>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Components {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::Components" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("schemas" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , crate :: schema :: SchemaObject , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("responses" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Response , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("parameters" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Parameter , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("examples" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Example , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("request_bodies" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < RequestBody , > , > > ,) . optional () . json_name ("requestBodies") , :: sidex :: shape :: FieldShape :: new ("headers" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Header , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("security_schemes" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < SecurityScheme , > , > > ,) . optional () . json_name ("securitySchemes") , :: sidex :: shape :: FieldShape :: new ("links" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Link , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("callbacks" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Callback , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("path_items" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < PathItem , > , > > ,) . optional () . json_name ("pathItems")]))) . with_docs ("A [Components Object](https://spec.openapis.org/oas/v3.1.0#components-object) (4.8.7).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for Components {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Components {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.schemas
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.responses
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.parameters
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.examples
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.request_bodies
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.headers
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.security_schemes
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                7usize => {
                    self.links
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                8usize => {
                    self.callbacks
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                9usize => {
                    self.path_items
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Components {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<
                ::sidex::types::Map<String, crate::schema::SchemaObject>,
            >::None;
            let mut __field_1 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Response>>>::None;
            let mut __field_2 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Parameter>>>::None;
            let mut __field_3 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Example>>>::None;
            let mut __field_4 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<RequestBody>>>::None;
            let mut __field_5 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Header>>>::None;
            let mut __field_6 = ::std::option::Option::<
                ::sidex::types::Map<String, MaybeRef<SecurityScheme>>,
            >::None;
            let mut __field_7 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Link>>>::None;
            let mut __field_8 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Callback>>>::None;
            let mut __field_9 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<PathItem>>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            crate::schema::SchemaObject,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Response>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Parameter>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Example>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    4usize => {
                        __field_4 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<RequestBody>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    5usize => {
                        __field_5 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Header>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    6usize => {
                        __field_6 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<SecurityScheme>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    7usize => {
                        __field_7 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Link>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    8usize => {
                        __field_8 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Callback>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    9usize => {
                        __field_9 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<PathItem>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                schemas: __field_0,
                responses: __field_1,
                parameters: __field_2,
                examples: __field_3,
                request_bodies: __field_4,
                headers: __field_5,
                security_schemes: __field_6,
                links: __field_7,
                callbacks: __field_8,
                path_items: __field_9,
            })
        }
    }
    impl Components {
        #[doc = "Creates a new [`Components`]."]
        pub fn new() -> Self {
            Self {
                schemas: ::std::default::Default::default(),
                responses: ::std::default::Default::default(),
                parameters: ::std::default::Default::default(),
                examples: ::std::default::Default::default(),
                request_bodies: ::std::default::Default::default(),
                headers: ::std::default::Default::default(),
                security_schemes: ::std::default::Default::default(),
                links: ::std::default::Default::default(),
                callbacks: ::std::default::Default::default(),
                path_items: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `schemas`."]
        pub fn set_schemas(
            &mut self,
            schemas: ::std::option::Option<
                ::sidex::types::Map<String, crate::schema::SchemaObject>,
            >,
        ) -> &mut Self {
            self.schemas = schemas;
            self
        }
        #[doc = "Sets the value of `schemas`."]
        pub fn with_schemas(
            mut self,
            schemas: ::std::option::Option<
                ::sidex::types::Map<String, crate::schema::SchemaObject>,
            >,
        ) -> Self {
            self.schemas = schemas;
            self
        }
        #[doc = "Sets the value of `responses`."]
        pub fn set_responses(
            &mut self,
            responses: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Response>>>,
        ) -> &mut Self {
            self.responses = responses;
            self
        }
        #[doc = "Sets the value of `responses`."]
        pub fn with_responses(
            mut self,
            responses: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Response>>>,
        ) -> Self {
            self.responses = responses;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn set_parameters(
            &mut self,
            parameters: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Parameter>>>,
        ) -> &mut Self {
            self.parameters = parameters;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn with_parameters(
            mut self,
            parameters: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Parameter>>>,
        ) -> Self {
            self.parameters = parameters;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn set_examples(
            &mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> &mut Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn with_examples(
            mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `request_bodies`."]
        pub fn set_request_bodies(
            &mut self,
            request_bodies: ::std::option::Option<
                ::sidex::types::Map<String, MaybeRef<RequestBody>>,
            >,
        ) -> &mut Self {
            self.request_bodies = request_bodies;
            self
        }
        #[doc = "Sets the value of `request_bodies`."]
        pub fn with_request_bodies(
            mut self,
            request_bodies: ::std::option::Option<
                ::sidex::types::Map<String, MaybeRef<RequestBody>>,
            >,
        ) -> Self {
            self.request_bodies = request_bodies;
            self
        }
        #[doc = "Sets the value of `headers`."]
        pub fn set_headers(
            &mut self,
            headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        ) -> &mut Self {
            self.headers = headers;
            self
        }
        #[doc = "Sets the value of `headers`."]
        pub fn with_headers(
            mut self,
            headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        ) -> Self {
            self.headers = headers;
            self
        }
        #[doc = "Sets the value of `security_schemes`."]
        pub fn set_security_schemes(
            &mut self,
            security_schemes: ::std::option::Option<
                ::sidex::types::Map<String, MaybeRef<SecurityScheme>>,
            >,
        ) -> &mut Self {
            self.security_schemes = security_schemes;
            self
        }
        #[doc = "Sets the value of `security_schemes`."]
        pub fn with_security_schemes(
            mut self,
            security_schemes: ::std::option::Option<
                ::sidex::types::Map<String, MaybeRef<SecurityScheme>>,
            >,
        ) -> Self {
            self.security_schemes = security_schemes;
            self
        }
        #[doc = "Sets the value of `links`."]
        pub fn set_links(
            &mut self,
            links: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Link>>>,
        ) -> &mut Self {
            self.links = links;
            self
        }
        #[doc = "Sets the value of `links`."]
        pub fn with_links(
            mut self,
            links: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Link>>>,
        ) -> Self {
            self.links = links;
            self
        }
        #[doc = "Sets the value of `callbacks`."]
        pub fn set_callbacks(
            &mut self,
            callbacks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Callback>>>,
        ) -> &mut Self {
            self.callbacks = callbacks;
            self
        }
        #[doc = "Sets the value of `callbacks`."]
        pub fn with_callbacks(
            mut self,
            callbacks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Callback>>>,
        ) -> Self {
            self.callbacks = callbacks;
            self
        }
        #[doc = "Sets the value of `path_items`."]
        pub fn set_path_items(
            &mut self,
            path_items: ::std::option::Option<::sidex::types::Map<String, MaybeRef<PathItem>>>,
        ) -> &mut Self {
            self.path_items = path_items;
            self
        }
        #[doc = "Sets the value of `path_items`."]
        pub fn with_path_items(
            mut self,
            path_items: ::std::option::Option<::sidex::types::Map<String, MaybeRef<PathItem>>>,
        ) -> Self {
            self.path_items = path_items;
            self
        }
    }
    impl ::std::default::Default for Components {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Components {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Components {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Paths Object](https://spec.openapis.org/oas/v3.1.0#paths-object) (4.8.8)\n"]
    #[derive(Clone, Debug)]
    pub struct Paths(pub(crate) ::sidex::types::Map<String, PathItem>);
    impl ::std::convert::From<Paths> for ::sidex::types::Map<String, PathItem> {
        fn from(wrapped: Paths) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Paths {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Paths",
            ::sidex::shape::ShapeKind::Wrapper(
                ::sidex::shape::shape_of::<::sidex::types::Map<String, PathItem>>,
            ),
        )
        .with_docs("A [Paths Object](https://spec.openapis.org/oas/v3.1.0#paths-object) (4.8.8)\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for Paths {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for Paths {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(
                <::sidex::types::Map<String, PathItem> as ::sidex::Decode>::decode(decoder)?,
            ))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Paths {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Paths {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Path Item Object](https://spec.openapis.org/oas/v3.1.0#path-item-object) (4.8.9)\n"]
    #[derive(Clone, Debug)]
    pub struct PathItem {
        #[doc = ""]
        pub reference: ::std::option::Option<String>,
        #[doc = ""]
        pub summary: ::std::option::Option<String>,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub get: ::std::option::Option<Operation>,
        #[doc = ""]
        pub put: ::std::option::Option<Operation>,
        #[doc = ""]
        pub post: ::std::option::Option<Operation>,
        #[doc = ""]
        pub delete: ::std::option::Option<Operation>,
        #[doc = ""]
        pub options: ::std::option::Option<Operation>,
        #[doc = ""]
        pub head: ::std::option::Option<Operation>,
        #[doc = ""]
        pub patch: ::std::option::Option<Operation>,
        #[doc = ""]
        pub trace: ::std::option::Option<Operation>,
        #[doc = ""]
        pub servers: ::std::option::Option<Vec<Server>>,
        #[doc = ""]
        pub parameters: ::std::option::Option<Vec<MaybeRef<Parameter>>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for PathItem {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::PathItem",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("reference", ::sidex::shape::shape_of::<String>)
                    .with_attrs(&[::sidex::shape::Attr::List {
                        path: "json",
                        args: &[::sidex::shape::Attr::Assign {
                            path: "name",
                            value: ::sidex::shape::AttrValue::String("$ref"),
                        }],
                    }])
                    .optional()
                    .json_name("$ref"),
                ::sidex::shape::FieldShape::new("summary", ::sidex::shape::shape_of::<String>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "description",
                    ::sidex::shape::shape_of::<Markdown>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new("get", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("put", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("post", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("delete", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("options", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("head", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("patch", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("trace", ::sidex::shape::shape_of::<Operation>)
                    .optional(),
                ::sidex::shape::FieldShape::new("servers", ::sidex::shape::shape_of::<Vec<Server>>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "parameters",
                    ::sidex::shape::shape_of::<Vec<MaybeRef<Parameter>>>,
                )
                .optional(),
            ])),
        )
        .with_docs(
            "A [Path Item Object](https://spec.openapis.org/oas/v3.1.0#path-item-object) (4.8.9)\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for PathItem {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for PathItem {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.reference
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.summary
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.get
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.put
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.post
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.delete
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                7usize => {
                    self.options
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                8usize => {
                    self.head
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                9usize => {
                    self.patch
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                10usize => {
                    self.trace
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                11usize => {
                    self.servers
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                12usize => {
                    self.parameters
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for PathItem {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<String>::None;
            let mut __field_2 = ::std::option::Option::<Markdown>::None;
            let mut __field_3 = ::std::option::Option::<Operation>::None;
            let mut __field_4 = ::std::option::Option::<Operation>::None;
            let mut __field_5 = ::std::option::Option::<Operation>::None;
            let mut __field_6 = ::std::option::Option::<Operation>::None;
            let mut __field_7 = ::std::option::Option::<Operation>::None;
            let mut __field_8 = ::std::option::Option::<Operation>::None;
            let mut __field_9 = ::std::option::Option::<Operation>::None;
            let mut __field_10 = ::std::option::Option::<Operation>::None;
            let mut __field_11 = ::std::option::Option::<Vec<Server>>::None;
            let mut __field_12 = ::std::option::Option::<Vec<MaybeRef<Parameter>>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    4usize => {
                        __field_4 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    5usize => {
                        __field_5 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    6usize => {
                        __field_6 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    7usize => {
                        __field_7 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    8usize => {
                        __field_8 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    9usize => {
                        __field_9 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    10usize => {
                        __field_10 = ::std::option::Option::Some(
                            <Operation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    11usize => {
                        __field_11 = ::std::option::Option::Some(
                            <Vec<Server> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    12usize => {
                        __field_12 = ::std::option::Option::Some(
                            <Vec<MaybeRef<Parameter>> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                reference: __field_0,
                summary: __field_1,
                description: __field_2,
                get: __field_3,
                put: __field_4,
                post: __field_5,
                delete: __field_6,
                options: __field_7,
                head: __field_8,
                patch: __field_9,
                trace: __field_10,
                servers: __field_11,
                parameters: __field_12,
            })
        }
    }
    impl PathItem {
        #[doc = "Creates a new [`PathItem`]."]
        pub fn new() -> Self {
            Self {
                reference: ::std::default::Default::default(),
                summary: ::std::default::Default::default(),
                description: ::std::default::Default::default(),
                get: ::std::default::Default::default(),
                put: ::std::default::Default::default(),
                post: ::std::default::Default::default(),
                delete: ::std::default::Default::default(),
                options: ::std::default::Default::default(),
                head: ::std::default::Default::default(),
                patch: ::std::default::Default::default(),
                trace: ::std::default::Default::default(),
                servers: ::std::default::Default::default(),
                parameters: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `reference`."]
        pub fn set_reference(&mut self, reference: ::std::option::Option<String>) -> &mut Self {
            self.reference = reference;
            self
        }
        #[doc = "Sets the value of `reference`."]
        pub fn with_reference(mut self, reference: ::std::option::Option<String>) -> Self {
            self.reference = reference;
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn set_summary(&mut self, summary: ::std::option::Option<String>) -> &mut Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn with_summary(mut self, summary: ::std::option::Option<String>) -> Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `get`."]
        pub fn set_get(&mut self, get: ::std::option::Option<Operation>) -> &mut Self {
            self.get = get;
            self
        }
        #[doc = "Sets the value of `get`."]
        pub fn with_get(mut self, get: ::std::option::Option<Operation>) -> Self {
            self.get = get;
            self
        }
        #[doc = "Sets the value of `put`."]
        pub fn set_put(&mut self, put: ::std::option::Option<Operation>) -> &mut Self {
            self.put = put;
            self
        }
        #[doc = "Sets the value of `put`."]
        pub fn with_put(mut self, put: ::std::option::Option<Operation>) -> Self {
            self.put = put;
            self
        }
        #[doc = "Sets the value of `post`."]
        pub fn set_post(&mut self, post: ::std::option::Option<Operation>) -> &mut Self {
            self.post = post;
            self
        }
        #[doc = "Sets the value of `post`."]
        pub fn with_post(mut self, post: ::std::option::Option<Operation>) -> Self {
            self.post = post;
            self
        }
        #[doc = "Sets the value of `delete`."]
        pub fn set_delete(&mut self, delete: ::std::option::Option<Operation>) -> &mut Self {
            self.delete = delete;
            self
        }
        #[doc = "Sets the value of `delete`."]
        pub fn with_delete(mut self, delete: ::std::option::Option<Operation>) -> Self {
            self.delete = delete;
            self
        }
        #[doc = "Sets the value of `options`."]
        pub fn set_options(&mut self, options: ::std::option::Option<Operation>) -> &mut Self {
            self.options = options;
            self
        }
        #[doc = "Sets the value of `options`."]
        pub fn with_options(mut self, options: ::std::option::Option<Operation>) -> Self {
            self.options = options;
            self
        }
        #[doc = "Sets the value of `head`."]
        pub fn set_head(&mut self, head: ::std::option::Option<Operation>) -> &mut Self {
            self.head = head;
            self
        }
        #[doc = "Sets the value of `head`."]
        pub fn with_head(mut self, head: ::std::option::Option<Operation>) -> Self {
            self.head = head;
            self
        }
        #[doc = "Sets the value of `patch`."]
        pub fn set_patch(&mut self, patch: ::std::option::Option<Operation>) -> &mut Self {
            self.patch = patch;
            self
        }
        #[doc = "Sets the value of `patch`."]
        pub fn with_patch(mut self, patch: ::std::option::Option<Operation>) -> Self {
            self.patch = patch;
            self
        }
        #[doc = "Sets the value of `trace`."]
        pub fn set_trace(&mut self, trace: ::std::option::Option<Operation>) -> &mut Self {
            self.trace = trace;
            self
        }
        #[doc = "Sets the value of `trace`."]
        pub fn with_trace(mut self, trace: ::std::option::Option<Operation>) -> Self {
            self.trace = trace;
            self
        }
        #[doc = "Sets the value of `servers`."]
        pub fn set_servers(&mut self, servers: ::std::option::Option<Vec<Server>>) -> &mut Self {
            self.servers = servers;
            self
        }
        #[doc = "Sets the value of `servers`."]
        pub fn with_servers(mut self, servers: ::std::option::Option<Vec<Server>>) -> Self {
            self.servers = servers;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn set_parameters(
            &mut self,
            parameters: ::std::option::Option<Vec<MaybeRef<Parameter>>>,
        ) -> &mut Self {
            self.parameters = parameters;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn with_parameters(
            mut self,
            parameters: ::std::option::Option<Vec<MaybeRef<Parameter>>>,
        ) -> Self {
            self.parameters = parameters;
            self
        }
    }
    impl ::std::default::Default for PathItem {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for PathItem {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for PathItem {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "An [Operation Object](https://spec.openapis.org/oas/v3.1.0#operation-object) (4.8.10)\n"]
    #[derive(Clone, Debug)]
    pub struct Operation {
        #[doc = ""]
        pub tags: ::std::option::Option<Vec<String>>,
        #[doc = ""]
        pub summary: ::std::option::Option<String>,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub external_docs: ::std::option::Option<ExternalDocumentation>,
        #[doc = ""]
        pub operation_id: ::std::option::Option<String>,
        #[doc = ""]
        pub parameters: ::std::option::Option<Vec<MaybeRef<Parameter>>>,
        #[doc = ""]
        pub request_body: ::std::option::Option<MaybeRef<RequestBody>>,
        #[doc = ""]
        pub responses: ::std::option::Option<Responses>,
        #[doc = ""]
        pub callbacks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Callback>>>,
        #[doc = ""]
        pub deprecated: ::std::option::Option<bool>,
        #[doc = ""]
        pub security: ::std::option::Option<Vec<SecurityRequirement>>,
        #[doc = ""]
        pub servers: ::std::option::Option<Vec<Server>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Operation {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::Operation" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("tags" , :: sidex :: shape :: shape_of :: < Vec < String , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("summary" , :: sidex :: shape :: shape_of :: < String > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("description" , :: sidex :: shape :: shape_of :: < Markdown > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("external_docs" , :: sidex :: shape :: shape_of :: < ExternalDocumentation > ,) . optional () . json_name ("externalDocs") , :: sidex :: shape :: FieldShape :: new ("operation_id" , :: sidex :: shape :: shape_of :: < String > ,) . optional () . json_name ("operationId") , :: sidex :: shape :: FieldShape :: new ("parameters" , :: sidex :: shape :: shape_of :: < Vec < MaybeRef < Parameter , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("request_body" , :: sidex :: shape :: shape_of :: < MaybeRef < RequestBody , > > ,) . optional () . json_name ("requestBody") , :: sidex :: shape :: FieldShape :: new ("responses" , :: sidex :: shape :: shape_of :: < Responses > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("callbacks" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Callback , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("deprecated" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("security" , :: sidex :: shape :: shape_of :: < Vec < SecurityRequirement , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("servers" , :: sidex :: shape :: shape_of :: < Vec < Server , > > ,) . optional ()]))) . with_docs ("An [Operation Object](https://spec.openapis.org/oas/v3.1.0#operation-object) (4.8.10)\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for Operation {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Operation {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.tags
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.summary
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.external_docs
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.operation_id
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.parameters
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.request_body
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                7usize => {
                    self.responses
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                8usize => {
                    self.callbacks
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                9usize => {
                    self.deprecated
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                10usize => {
                    self.security
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                11usize => {
                    self.servers
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Operation {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<Vec<String>>::None;
            let mut __field_1 = ::std::option::Option::<String>::None;
            let mut __field_2 = ::std::option::Option::<Markdown>::None;
            let mut __field_3 = ::std::option::Option::<ExternalDocumentation>::None;
            let mut __field_4 = ::std::option::Option::<String>::None;
            let mut __field_5 = ::std::option::Option::<Vec<MaybeRef<Parameter>>>::None;
            let mut __field_6 = ::std::option::Option::<MaybeRef<RequestBody>>::None;
            let mut __field_7 = ::std::option::Option::<Responses>::None;
            let mut __field_8 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Callback>>>::None;
            let mut __field_9 = ::std::option::Option::<bool>::None;
            let mut __field_10 = ::std::option::Option::<Vec<SecurityRequirement>>::None;
            let mut __field_11 = ::std::option::Option::<Vec<Server>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <Vec<String> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(
                            <ExternalDocumentation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    4usize => {
                        __field_4 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    5usize => {
                        __field_5 = ::std::option::Option::Some(
                            <Vec<MaybeRef<Parameter>> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    6usize => {
                        __field_6 = ::std::option::Option::Some(
                            <MaybeRef<RequestBody> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    7usize => {
                        __field_7 = ::std::option::Option::Some(
                            <Responses as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    8usize => {
                        __field_8 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Callback>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    9usize => {
                        __field_9 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    10usize => {
                        __field_10 = ::std::option::Option::Some(
                            <Vec<SecurityRequirement> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    11usize => {
                        __field_11 = ::std::option::Option::Some(
                            <Vec<Server> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                tags: __field_0,
                summary: __field_1,
                description: __field_2,
                external_docs: __field_3,
                operation_id: __field_4,
                parameters: __field_5,
                request_body: __field_6,
                responses: __field_7,
                callbacks: __field_8,
                deprecated: __field_9,
                security: __field_10,
                servers: __field_11,
            })
        }
    }
    impl Operation {
        #[doc = "Creates a new [`Operation`]."]
        pub fn new() -> Self {
            Self {
                tags: ::std::default::Default::default(),
                summary: ::std::default::Default::default(),
                description: ::std::default::Default::default(),
                external_docs: ::std::default::Default::default(),
                operation_id: ::std::default::Default::default(),
                parameters: ::std::default::Default::default(),
                request_body: ::std::default::Default::default(),
                responses: ::std::default::Default::default(),
                callbacks: ::std::default::Default::default(),
                deprecated: ::std::default::Default::default(),
                security: ::std::default::Default::default(),
                servers: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `tags`."]
        pub fn set_tags(&mut self, tags: ::std::option::Option<Vec<String>>) -> &mut Self {
            self.tags = tags;
            self
        }
        #[doc = "Sets the value of `tags`."]
        pub fn with_tags(mut self, tags: ::std::option::Option<Vec<String>>) -> Self {
            self.tags = tags;
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn set_summary(&mut self, summary: ::std::option::Option<String>) -> &mut Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn with_summary(mut self, summary: ::std::option::Option<String>) -> Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `external_docs`."]
        pub fn set_external_docs(
            &mut self,
            external_docs: ::std::option::Option<ExternalDocumentation>,
        ) -> &mut Self {
            self.external_docs = external_docs;
            self
        }
        #[doc = "Sets the value of `external_docs`."]
        pub fn with_external_docs(
            mut self,
            external_docs: ::std::option::Option<ExternalDocumentation>,
        ) -> Self {
            self.external_docs = external_docs;
            self
        }
        #[doc = "Sets the value of `operation_id`."]
        pub fn set_operation_id(
            &mut self,
            operation_id: ::std::option::Option<String>,
        ) -> &mut Self {
            self.operation_id = operation_id;
            self
        }
        #[doc = "Sets the value of `operation_id`."]
        pub fn with_operation_id(mut self, operation_id: ::std::option::Option<String>) -> Self {
            self.operation_id = operation_id;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn set_parameters(
            &mut self,
            parameters: ::std::option::Option<Vec<MaybeRef<Parameter>>>,
        ) -> &mut Self {
            self.parameters = parameters;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn with_parameters(
            mut self,
            parameters: ::std::option::Option<Vec<MaybeRef<Parameter>>>,
        ) -> Self {
            self.parameters = parameters;
            self
        }
        #[doc = "Sets the value of `request_body`."]
        pub fn set_request_body(
            &mut self,
            request_body: ::std::option::Option<MaybeRef<RequestBody>>,
        ) -> &mut Self {
            self.request_body = request_body;
            self
        }
        #[doc = "Sets the value of `request_body`."]
        pub fn with_request_body(
            mut self,
            request_body: ::std::option::Option<MaybeRef<RequestBody>>,
        ) -> Self {
            self.request_body = request_body;
            self
        }
        #[doc = "Sets the value of `responses`."]
        pub fn set_responses(&mut self, responses: ::std::option::Option<Responses>) -> &mut Self {
            self.responses = responses;
            self
        }
        #[doc = "Sets the value of `responses`."]
        pub fn with_responses(mut self, responses: ::std::option::Option<Responses>) -> Self {
            self.responses = responses;
            self
        }
        #[doc = "Sets the value of `callbacks`."]
        pub fn set_callbacks(
            &mut self,
            callbacks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Callback>>>,
        ) -> &mut Self {
            self.callbacks = callbacks;
            self
        }
        #[doc = "Sets the value of `callbacks`."]
        pub fn with_callbacks(
            mut self,
            callbacks: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Callback>>>,
        ) -> Self {
            self.callbacks = callbacks;
            self
        }
        #[doc = "Sets the value of `deprecated`."]
        pub fn set_deprecated(&mut self, deprecated: ::std::option::Option<bool>) -> &mut Self {
            self.deprecated = deprecated;
            self
        }
        #[doc = "Sets the value of `deprecated`."]
        pub fn with_deprecated(mut self, deprecated: ::std::option::Option<bool>) -> Self {
            self.deprecated = deprecated;
            self
        }
        #[doc = "Sets the value of `security`."]
        pub fn set_security(
            &mut self,
            security: ::std::option::Option<Vec<SecurityRequirement>>,
        ) -> &mut Self {
            self.security = security;
            self
        }
        #[doc = "Sets the value of `security`."]
        pub fn with_security(
            mut self,
            security: ::std::option::Option<Vec<SecurityRequirement>>,
        ) -> Self {
            self.security = security;
            self
        }
        #[doc = "Sets the value of `servers`."]
        pub fn set_servers(&mut self, servers: ::std::option::Option<Vec<Server>>) -> &mut Self {
            self.servers = servers;
            self
        }
        #[doc = "Sets the value of `servers`."]
        pub fn with_servers(mut self, servers: ::std::option::Option<Vec<Server>>) -> Self {
            self.servers = servers;
            self
        }
    }
    impl ::std::default::Default for Operation {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Operation {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Operation {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "An [External Documentation Object](https://spec.openapis.org/oas/v3.1.0#external-documentation-object) (4.8.11).\n"]
    #[derive(Clone, Debug)]
    pub struct ExternalDocumentation {
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub url: Url,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for ExternalDocumentation {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::ExternalDocumentation" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("description" , :: sidex :: shape :: shape_of :: < Markdown > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("url" , :: sidex :: shape :: shape_of :: < Url > ,)]))) . with_docs ("An [External Documentation Object](https://spec.openapis.org/oas/v3.1.0#external-documentation-object) (4.8.11).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for ExternalDocumentation {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for ExternalDocumentation {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.url)),
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for ExternalDocumentation {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<Markdown>::None;
            let mut __field_1 = ::std::option::Option::<Url>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 =
                            ::std::option::Option::Some(<Url as ::sidex::Decode>::decode(decoder)?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                description: __field_0,
                url: __field_1.ok_or_else(|| ::sidex::DecodeError::new("missing field `url`"))?,
            })
        }
    }
    impl ExternalDocumentation {
        #[doc = "Creates a new [`ExternalDocumentation`]."]
        pub fn new(url: Url) -> Self {
            Self {
                url: url,
                description: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `url`."]
        pub fn set_url(&mut self, url: Url) -> &mut Self {
            self.url = url;
            self
        }
        #[doc = "Sets the value of `url`."]
        pub fn with_url(mut self, url: Url) -> Self {
            self.url = url;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for ExternalDocumentation {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for ExternalDocumentation {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "Any JSON value.\n"]
    pub type Any = ::sidex::types::JsonValue;
    #[doc = "A [Parameter Object](https://spec.openapis.org/oas/v3.1.0#parameter-object) (4.8.12).\n"]
    #[derive(Clone, Debug)]
    pub struct Parameter {
        #[doc = ""]
        pub name: String,
        #[doc = ""]
        pub location: ParameterLocation,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub required: ::std::option::Option<bool>,
        #[doc = ""]
        pub deprecated: ::std::option::Option<bool>,
        #[doc = ""]
        pub allow_empty_value: ::std::option::Option<bool>,
        #[doc = ""]
        pub style: ::std::option::Option<String>,
        #[doc = ""]
        pub explode: ::std::option::Option<bool>,
        #[doc = ""]
        pub allow_reserved: ::std::option::Option<bool>,
        #[doc = ""]
        pub schema: ::std::option::Option<crate::schema::SchemaObject>,
        #[doc = ""]
        pub example: ::std::option::Option<Any>,
        #[doc = ""]
        pub examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        #[doc = ""]
        pub content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Parameter {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::Parameter" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("name" , :: sidex :: shape :: shape_of :: < String > ,) , :: sidex :: shape :: FieldShape :: new ("location" , :: sidex :: shape :: shape_of :: < ParameterLocation > ,) . with_attrs (& [:: sidex :: shape :: Attr :: List { path : "json" , args : & [:: sidex :: shape :: Attr :: Assign { path : "name" , value : :: sidex :: shape :: AttrValue :: String ("in") }] }]) . json_name ("in") , :: sidex :: shape :: FieldShape :: new ("description" , :: sidex :: shape :: shape_of :: < Markdown > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("required" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("deprecated" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("allow_empty_value" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () . json_name ("allowEmptyValue") , :: sidex :: shape :: FieldShape :: new ("style" , :: sidex :: shape :: shape_of :: < String > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("explode" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("allow_reserved" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () . json_name ("allowReserved") , :: sidex :: shape :: FieldShape :: new ("schema" , :: sidex :: shape :: shape_of :: < crate :: schema :: SchemaObject > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("example" , :: sidex :: shape :: shape_of :: < Any > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("examples" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Example , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("content" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MediaType , > > ,) . optional ()]))) . with_docs ("A [Parameter Object](https://spec.openapis.org/oas/v3.1.0#parameter-object) (4.8.12).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for Parameter {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Parameter {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.name)),
                1usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.location)),
                2usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.required
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.deprecated
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.allow_empty_value
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.style
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                7usize => {
                    self.explode
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                8usize => {
                    self.allow_reserved
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                9usize => {
                    self.schema
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                10usize => {
                    self.example
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                11usize => {
                    self.examples
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                12usize => {
                    self.content
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Parameter {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<ParameterLocation>::None;
            let mut __field_2 = ::std::option::Option::<Markdown>::None;
            let mut __field_3 = ::std::option::Option::<bool>::None;
            let mut __field_4 = ::std::option::Option::<bool>::None;
            let mut __field_5 = ::std::option::Option::<bool>::None;
            let mut __field_6 = ::std::option::Option::<String>::None;
            let mut __field_7 = ::std::option::Option::<bool>::None;
            let mut __field_8 = ::std::option::Option::<bool>::None;
            let mut __field_9 = ::std::option::Option::<crate::schema::SchemaObject>::None;
            let mut __field_10 = ::std::option::Option::<Any>::None;
            let mut __field_11 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Example>>>::None;
            let mut __field_12 =
                ::std::option::Option::<::sidex::types::Map<String, MediaType>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <ParameterLocation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    4usize => {
                        __field_4 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    5usize => {
                        __field_5 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    6usize => {
                        __field_6 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    7usize => {
                        __field_7 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    8usize => {
                        __field_8 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    9usize => {
                        __field_9 = ::std::option::Option::Some(
                            <crate::schema::SchemaObject as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    10usize => {
                        __field_10 =
                            ::std::option::Option::Some(<Any as ::sidex::Decode>::decode(decoder)?)
                    }
                    11usize => {
                        __field_11 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Example>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    12usize => {
                        __field_12 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MediaType,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                name: __field_0.ok_or_else(|| ::sidex::DecodeError::new("missing field `name`"))?,
                location: __field_1
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `in`"))?,
                description: __field_2,
                required: __field_3,
                deprecated: __field_4,
                allow_empty_value: __field_5,
                style: __field_6,
                explode: __field_7,
                allow_reserved: __field_8,
                schema: __field_9,
                example: __field_10,
                examples: __field_11,
                content: __field_12,
            })
        }
    }
    impl Parameter {
        #[doc = "Creates a new [`Parameter`]."]
        pub fn new(name: impl ::std::convert::Into<String>, location: ParameterLocation) -> Self {
            Self {
                name: name.into(),
                location: location,
                description: ::std::default::Default::default(),
                required: ::std::default::Default::default(),
                deprecated: ::std::default::Default::default(),
                allow_empty_value: ::std::default::Default::default(),
                style: ::std::default::Default::default(),
                explode: ::std::default::Default::default(),
                allow_reserved: ::std::default::Default::default(),
                schema: ::std::default::Default::default(),
                example: ::std::default::Default::default(),
                examples: ::std::default::Default::default(),
                content: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `name`."]
        pub fn set_name(&mut self, name: impl ::std::convert::Into<String>) -> &mut Self {
            self.name = name.into();
            self
        }
        #[doc = "Sets the value of `name`."]
        pub fn with_name(mut self, name: impl ::std::convert::Into<String>) -> Self {
            self.name = name.into();
            self
        }
        #[doc = "Sets the value of `location`."]
        pub fn set_location(&mut self, location: ParameterLocation) -> &mut Self {
            self.location = location;
            self
        }
        #[doc = "Sets the value of `location`."]
        pub fn with_location(mut self, location: ParameterLocation) -> Self {
            self.location = location;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `required`."]
        pub fn set_required(&mut self, required: ::std::option::Option<bool>) -> &mut Self {
            self.required = required;
            self
        }
        #[doc = "Sets the value of `required`."]
        pub fn with_required(mut self, required: ::std::option::Option<bool>) -> Self {
            self.required = required;
            self
        }
        #[doc = "Sets the value of `deprecated`."]
        pub fn set_deprecated(&mut self, deprecated: ::std::option::Option<bool>) -> &mut Self {
            self.deprecated = deprecated;
            self
        }
        #[doc = "Sets the value of `deprecated`."]
        pub fn with_deprecated(mut self, deprecated: ::std::option::Option<bool>) -> Self {
            self.deprecated = deprecated;
            self
        }
        #[doc = "Sets the value of `allow_empty_value`."]
        pub fn set_allow_empty_value(
            &mut self,
            allow_empty_value: ::std::option::Option<bool>,
        ) -> &mut Self {
            self.allow_empty_value = allow_empty_value;
            self
        }
        #[doc = "Sets the value of `allow_empty_value`."]
        pub fn with_allow_empty_value(
            mut self,
            allow_empty_value: ::std::option::Option<bool>,
        ) -> Self {
            self.allow_empty_value = allow_empty_value;
            self
        }
        #[doc = "Sets the value of `style`."]
        pub fn set_style(&mut self, style: ::std::option::Option<String>) -> &mut Self {
            self.style = style;
            self
        }
        #[doc = "Sets the value of `style`."]
        pub fn with_style(mut self, style: ::std::option::Option<String>) -> Self {
            self.style = style;
            self
        }
        #[doc = "Sets the value of `explode`."]
        pub fn set_explode(&mut self, explode: ::std::option::Option<bool>) -> &mut Self {
            self.explode = explode;
            self
        }
        #[doc = "Sets the value of `explode`."]
        pub fn with_explode(mut self, explode: ::std::option::Option<bool>) -> Self {
            self.explode = explode;
            self
        }
        #[doc = "Sets the value of `allow_reserved`."]
        pub fn set_allow_reserved(
            &mut self,
            allow_reserved: ::std::option::Option<bool>,
        ) -> &mut Self {
            self.allow_reserved = allow_reserved;
            self
        }
        #[doc = "Sets the value of `allow_reserved`."]
        pub fn with_allow_reserved(mut self, allow_reserved: ::std::option::Option<bool>) -> Self {
            self.allow_reserved = allow_reserved;
            self
        }
        #[doc = "Sets the value of `schema`."]
        pub fn set_schema(
            &mut self,
            schema: ::std::option::Option<crate::schema::SchemaObject>,
        ) -> &mut Self {
            self.schema = schema;
            self
        }
        #[doc = "Sets the value of `schema`."]
        pub fn with_schema(
            mut self,
            schema: ::std::option::Option<crate::schema::SchemaObject>,
        ) -> Self {
            self.schema = schema;
            self
        }
        #[doc = "Sets the value of `example`."]
        pub fn set_example(&mut self, example: ::std::option::Option<Any>) -> &mut Self {
            self.example = example;
            self
        }
        #[doc = "Sets the value of `example`."]
        pub fn with_example(mut self, example: ::std::option::Option<Any>) -> Self {
            self.example = example;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn set_examples(
            &mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> &mut Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn with_examples(
            mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn set_content(
            &mut self,
            content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
        ) -> &mut Self {
            self.content = content;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn with_content(
            mut self,
            content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
        ) -> Self {
            self.content = content;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Parameter {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Parameter {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "Location of a parameter or an API key.\n"]
    #[derive(Clone, Debug)]
    pub enum ParameterLocation {
        #[doc = ""]
        Query,
        #[doc = ""]
        Header,
        #[doc = ""]
        Path,
        #[doc = ""]
        Cookie,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for ParameterLocation {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::ParameterLocation",
            ::sidex::shape::ShapeKind::Variant(
                ::sidex::shape::VariantShape::new(&[
                    ::sidex::shape::CaseShape::new("Query", ::std::option::Option::None)
                        .json_name("query"),
                    ::sidex::shape::CaseShape::new("Header", ::std::option::Option::None)
                        .json_name("header"),
                    ::sidex::shape::CaseShape::new("Path", ::std::option::Option::None)
                        .json_name("path"),
                    ::sidex::shape::CaseShape::new("Cookie", ::std::option::Option::None)
                        .json_name("cookie"),
                ])
                .json_tagging(::sidex::formats::json::Tagging::External),
            ),
        )
        .with_docs("Location of a parameter or an API key.\n")
        .with_attrs(&[::sidex::shape::Attr::List {
            path: "json",
            args: &[
                ::sidex::shape::Attr::Assign {
                    path: "rename_all",
                    value: ::sidex::shape::AttrValue::String("lowercase"),
                },
                ::sidex::shape::Attr::Assign {
                    path: "tagged",
                    value: ::sidex::shape::AttrValue::Path("externally"),
                },
            ],
        }]);
    }
    #[automatically_derived]
    impl ::sidex::Encode for ParameterLocation {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Variant(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::VariantView for ParameterLocation {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn case(&self) -> usize {
            match *self {
                Self::Query => 0usize,
                Self::Header => 1usize,
                Self::Path => 2usize,
                Self::Cookie => 3usize,
            }
        }
        fn payload(&self) -> ::std::option::Option<::sidex::View<'_>> {
            match self {
                Self::Query => ::std::option::Option::None,
                Self::Header => ::std::option::Option::None,
                Self::Path => ::std::option::Option::None,
                Self::Cookie => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for ParameterLocation {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut out = ::std::option::Option::<Self>::None;
            decoder.variant(<Self as ::sidex::Shaped>::SHAPE, &mut |case, decoder| {
                out = ::std::option::Option::Some(match case {
                    0usize => Self::Query,
                    1usize => Self::Header,
                    2usize => Self::Path,
                    3usize => Self::Cookie,
                    _ => {
                        return ::std::result::Result::Err(::sidex::DecodeError::new(
                            "unknown case",
                        ));
                    }
                });
                ::std::result::Result::Ok(())
            })?;
            out.ok_or_else(|| ::sidex::DecodeError::new("missing case"))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for ParameterLocation {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for ParameterLocation {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Request Body Object](https://spec.openapis.org/oas/v3.1.0#request-body-object) (4.8.13).\n"]
    #[derive(Clone, Debug)]
    pub struct RequestBody {
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub content: ::sidex::types::Map<String, MediaType>,
        #[doc = ""]
        pub required: ::std::option::Option<bool>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for RequestBody {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::RequestBody" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("description" , :: sidex :: shape :: shape_of :: < Markdown > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("content" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MediaType , > > ,) , :: sidex :: shape :: FieldShape :: new ("required" , :: sidex :: shape :: shape_of :: < bool > ,) . optional ()]))) . with_docs ("A [Request Body Object](https://spec.openapis.org/oas/v3.1.0#request-body-object) (4.8.13).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for RequestBody {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for RequestBody {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.content)),
                2usize => {
                    self.required
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for RequestBody {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<Markdown>::None;
            let mut __field_1 =
                ::std::option::Option::<::sidex::types::Map<String, MediaType>>::None;
            let mut __field_2 = ::std::option::Option::<bool>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MediaType,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    2usize => {
                        __field_2 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                description: __field_0,
                content: __field_1
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `content`"))?,
                required: __field_2,
            })
        }
    }
    impl RequestBody {
        #[doc = "Creates a new [`RequestBody`]."]
        pub fn new(content: ::sidex::types::Map<String, MediaType>) -> Self {
            Self {
                content: content,
                description: ::std::default::Default::default(),
                required: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn set_content(
            &mut self,
            content: ::sidex::types::Map<String, MediaType>,
        ) -> &mut Self {
            self.content = content;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn with_content(mut self, content: ::sidex::types::Map<String, MediaType>) -> Self {
            self.content = content;
            self
        }
        #[doc = "Sets the value of `required`."]
        pub fn set_required(&mut self, required: ::std::option::Option<bool>) -> &mut Self {
            self.required = required;
            self
        }
        #[doc = "Sets the value of `required`."]
        pub fn with_required(mut self, required: ::std::option::Option<bool>) -> Self {
            self.required = required;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for RequestBody {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for RequestBody {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Media Type Object](https://spec.openapis.org/oas/v3.1.0#media-type-object) (4.8.14).\n"]
    #[derive(Clone, Debug)]
    pub struct MediaType {
        #[doc = ""]
        pub schema: ::std::option::Option<crate::schema::SchemaObject>,
        #[doc = ""]
        pub example: ::std::option::Option<Any>,
        #[doc = ""]
        pub examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        #[doc = ""]
        pub encoding: ::std::option::Option<::sidex::types::Map<String, Encoding>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for MediaType {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::MediaType" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("schema" , :: sidex :: shape :: shape_of :: < crate :: schema :: SchemaObject > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("example" , :: sidex :: shape :: shape_of :: < Any > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("examples" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Example , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("encoding" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , Encoding , > > ,) . optional ()]))) . with_docs ("A [Media Type Object](https://spec.openapis.org/oas/v3.1.0#media-type-object) (4.8.14).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for MediaType {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for MediaType {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.schema
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.example
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.examples
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.encoding
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for MediaType {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<crate::schema::SchemaObject>::None;
            let mut __field_1 = ::std::option::Option::<Any>::None;
            let mut __field_2 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Example>>>::None;
            let mut __field_3 =
                ::std::option::Option::<::sidex::types::Map<String, Encoding>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <crate::schema::SchemaObject as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 =
                            ::std::option::Option::Some(<Any as ::sidex::Decode>::decode(decoder)?)
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Example>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            Encoding,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                schema: __field_0,
                example: __field_1,
                examples: __field_2,
                encoding: __field_3,
            })
        }
    }
    impl MediaType {
        #[doc = "Creates a new [`MediaType`]."]
        pub fn new() -> Self {
            Self {
                schema: ::std::default::Default::default(),
                example: ::std::default::Default::default(),
                examples: ::std::default::Default::default(),
                encoding: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `schema`."]
        pub fn set_schema(
            &mut self,
            schema: ::std::option::Option<crate::schema::SchemaObject>,
        ) -> &mut Self {
            self.schema = schema;
            self
        }
        #[doc = "Sets the value of `schema`."]
        pub fn with_schema(
            mut self,
            schema: ::std::option::Option<crate::schema::SchemaObject>,
        ) -> Self {
            self.schema = schema;
            self
        }
        #[doc = "Sets the value of `example`."]
        pub fn set_example(&mut self, example: ::std::option::Option<Any>) -> &mut Self {
            self.example = example;
            self
        }
        #[doc = "Sets the value of `example`."]
        pub fn with_example(mut self, example: ::std::option::Option<Any>) -> Self {
            self.example = example;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn set_examples(
            &mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> &mut Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn with_examples(
            mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `encoding`."]
        pub fn set_encoding(
            &mut self,
            encoding: ::std::option::Option<::sidex::types::Map<String, Encoding>>,
        ) -> &mut Self {
            self.encoding = encoding;
            self
        }
        #[doc = "Sets the value of `encoding`."]
        pub fn with_encoding(
            mut self,
            encoding: ::std::option::Option<::sidex::types::Map<String, Encoding>>,
        ) -> Self {
            self.encoding = encoding;
            self
        }
    }
    impl ::std::default::Default for MediaType {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for MediaType {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for MediaType {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "An [Encoding Object](https://spec.openapis.org/oas/v3.1.0#encoding-object) (4.8.15).\n"]
    #[derive(Clone, Debug)]
    pub struct Encoding {
        #[doc = ""]
        pub content_type: ::std::option::Option<String>,
        #[doc = ""]
        pub headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        #[doc = ""]
        pub style: ::std::option::Option<String>,
        #[doc = ""]
        pub explode: ::std::option::Option<bool>,
        #[doc = ""]
        pub allow_reserved: ::std::option::Option<bool>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Encoding {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::Encoding" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("content_type" , :: sidex :: shape :: shape_of :: < String > ,) . optional () . json_name ("contentType") , :: sidex :: shape :: FieldShape :: new ("headers" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Header , > , > > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("style" , :: sidex :: shape :: shape_of :: < String > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("explode" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("allow_reserved" , :: sidex :: shape :: shape_of :: < bool > ,) . optional () . json_name ("allowReserved")]))) . with_docs ("An [Encoding Object](https://spec.openapis.org/oas/v3.1.0#encoding-object) (4.8.15).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for Encoding {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Encoding {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.content_type
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.headers
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.style
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.explode
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.allow_reserved
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Encoding {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Header>>>::None;
            let mut __field_2 = ::std::option::Option::<String>::None;
            let mut __field_3 = ::std::option::Option::<bool>::None;
            let mut __field_4 = ::std::option::Option::<bool>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Header>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    4usize => {
                        __field_4 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                content_type: __field_0,
                headers: __field_1,
                style: __field_2,
                explode: __field_3,
                allow_reserved: __field_4,
            })
        }
    }
    impl Encoding {
        #[doc = "Creates a new [`Encoding`]."]
        pub fn new() -> Self {
            Self {
                content_type: ::std::default::Default::default(),
                headers: ::std::default::Default::default(),
                style: ::std::default::Default::default(),
                explode: ::std::default::Default::default(),
                allow_reserved: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `content_type`."]
        pub fn set_content_type(
            &mut self,
            content_type: ::std::option::Option<String>,
        ) -> &mut Self {
            self.content_type = content_type;
            self
        }
        #[doc = "Sets the value of `content_type`."]
        pub fn with_content_type(mut self, content_type: ::std::option::Option<String>) -> Self {
            self.content_type = content_type;
            self
        }
        #[doc = "Sets the value of `headers`."]
        pub fn set_headers(
            &mut self,
            headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        ) -> &mut Self {
            self.headers = headers;
            self
        }
        #[doc = "Sets the value of `headers`."]
        pub fn with_headers(
            mut self,
            headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        ) -> Self {
            self.headers = headers;
            self
        }
        #[doc = "Sets the value of `style`."]
        pub fn set_style(&mut self, style: ::std::option::Option<String>) -> &mut Self {
            self.style = style;
            self
        }
        #[doc = "Sets the value of `style`."]
        pub fn with_style(mut self, style: ::std::option::Option<String>) -> Self {
            self.style = style;
            self
        }
        #[doc = "Sets the value of `explode`."]
        pub fn set_explode(&mut self, explode: ::std::option::Option<bool>) -> &mut Self {
            self.explode = explode;
            self
        }
        #[doc = "Sets the value of `explode`."]
        pub fn with_explode(mut self, explode: ::std::option::Option<bool>) -> Self {
            self.explode = explode;
            self
        }
        #[doc = "Sets the value of `allow_reserved`."]
        pub fn set_allow_reserved(
            &mut self,
            allow_reserved: ::std::option::Option<bool>,
        ) -> &mut Self {
            self.allow_reserved = allow_reserved;
            self
        }
        #[doc = "Sets the value of `allow_reserved`."]
        pub fn with_allow_reserved(mut self, allow_reserved: ::std::option::Option<bool>) -> Self {
            self.allow_reserved = allow_reserved;
            self
        }
    }
    impl ::std::default::Default for Encoding {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Encoding {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Encoding {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Responses Object](https://spec.openapis.org/oas/v3.1.0#responses-object) (4.8.16).\n"]
    #[derive(Clone, Debug)]
    pub struct Responses(pub(crate) ::sidex::types::Map<String, MaybeRef<Response>>);
    impl ::std::convert::From<Responses> for ::sidex::types::Map<String, MaybeRef<Response>> {
        fn from(wrapped: Responses) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Responses {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::Responses" , :: sidex :: shape :: ShapeKind :: Wrapper (:: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , MaybeRef < Response , > , > >)) . with_docs ("A [Responses Object](https://spec.openapis.org/oas/v3.1.0#responses-object) (4.8.16).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for Responses {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for Responses {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(
                <::sidex::types::Map<String, MaybeRef<Response>> as ::sidex::Decode>::decode(
                    decoder,
                )?,
            ))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Responses {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Responses {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Response Object](https://spec.openapis.org/oas/v3.1.0#response-object) (4.8.17).\n"]
    #[derive(Clone, Debug)]
    pub struct Response {
        #[doc = ""]
        pub description: Markdown,
        #[doc = ""]
        pub headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        #[doc = ""]
        pub content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
        #[doc = ""]
        pub links: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Link>>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Response {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Response",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new(
                    "description",
                    ::sidex::shape::shape_of::<Markdown>,
                ),
                ::sidex::shape::FieldShape::new(
                    "headers",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, MaybeRef<Header>>>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "content",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, MediaType>>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "links",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, MaybeRef<Link>>>,
                )
                .optional(),
            ])),
        )
        .with_docs(
            "A [Response Object](https://spec.openapis.org/oas/v3.1.0#response-object) (4.8.17).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for Response {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Response {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.description)),
                1usize => {
                    self.headers
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.content
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.links
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Response {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<Markdown>::None;
            let mut __field_1 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Header>>>::None;
            let mut __field_2 =
                ::std::option::Option::<::sidex::types::Map<String, MediaType>>::None;
            let mut __field_3 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Link>>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Header>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MediaType,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Link>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                description: __field_0
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `description`"))?,
                headers: __field_1,
                content: __field_2,
                links: __field_3,
            })
        }
    }
    impl Response {
        #[doc = "Creates a new [`Response`]."]
        pub fn new(description: Markdown) -> Self {
            Self {
                description: description,
                headers: ::std::default::Default::default(),
                content: ::std::default::Default::default(),
                links: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(&mut self, description: Markdown) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: Markdown) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `headers`."]
        pub fn set_headers(
            &mut self,
            headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        ) -> &mut Self {
            self.headers = headers;
            self
        }
        #[doc = "Sets the value of `headers`."]
        pub fn with_headers(
            mut self,
            headers: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Header>>>,
        ) -> Self {
            self.headers = headers;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn set_content(
            &mut self,
            content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
        ) -> &mut Self {
            self.content = content;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn with_content(
            mut self,
            content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
        ) -> Self {
            self.content = content;
            self
        }
        #[doc = "Sets the value of `links`."]
        pub fn set_links(
            &mut self,
            links: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Link>>>,
        ) -> &mut Self {
            self.links = links;
            self
        }
        #[doc = "Sets the value of `links`."]
        pub fn with_links(
            mut self,
            links: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Link>>>,
        ) -> Self {
            self.links = links;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Response {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Response {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Callback Object](https://spec.openapis.org/oas/v3.1.0#callback-object) (4.8.18).\n"]
    #[derive(Clone, Debug)]
    pub struct Callback(pub(crate) ::sidex::types::Map<String, MaybeRef<PathItem>>);
    impl ::std::convert::From<Callback> for ::sidex::types::Map<String, MaybeRef<PathItem>> {
        fn from(wrapped: Callback) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Callback {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Callback",
            ::sidex::shape::ShapeKind::Wrapper(
                ::sidex::shape::shape_of::<::sidex::types::Map<String, MaybeRef<PathItem>>>,
            ),
        )
        .with_docs(
            "A [Callback Object](https://spec.openapis.org/oas/v3.1.0#callback-object) (4.8.18).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for Callback {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for Callback {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(
                <::sidex::types::Map<String, MaybeRef<PathItem>> as ::sidex::Decode>::decode(
                    decoder,
                )?,
            ))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Callback {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Callback {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "An [Example Object](https://spec.openapis.org/oas/v3.1.0#example-object) (4.8.19).\n"]
    #[derive(Clone, Debug)]
    pub struct Example {
        #[doc = ""]
        pub summary: ::std::option::Option<String>,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub value: ::std::option::Option<Any>,
        #[doc = ""]
        pub external_value: ::std::option::Option<String>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Example {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Example",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("summary", ::sidex::shape::shape_of::<String>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "description",
                    ::sidex::shape::shape_of::<Markdown>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new("value", ::sidex::shape::shape_of::<Any>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "external_value",
                    ::sidex::shape::shape_of::<String>,
                )
                .optional()
                .json_name("externalValue"),
            ])),
        )
        .with_docs(
            "An [Example Object](https://spec.openapis.org/oas/v3.1.0#example-object) (4.8.19).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for Example {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Example {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.summary
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.value
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.external_value
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Example {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<Markdown>::None;
            let mut __field_2 = ::std::option::Option::<Any>::None;
            let mut __field_3 = ::std::option::Option::<String>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 =
                            ::std::option::Option::Some(<Any as ::sidex::Decode>::decode(decoder)?)
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                summary: __field_0,
                description: __field_1,
                value: __field_2,
                external_value: __field_3,
            })
        }
    }
    impl Example {
        #[doc = "Creates a new [`Example`]."]
        pub fn new() -> Self {
            Self {
                summary: ::std::default::Default::default(),
                description: ::std::default::Default::default(),
                value: ::std::default::Default::default(),
                external_value: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `summary`."]
        pub fn set_summary(&mut self, summary: ::std::option::Option<String>) -> &mut Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn with_summary(mut self, summary: ::std::option::Option<String>) -> Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `value`."]
        pub fn set_value(&mut self, value: ::std::option::Option<Any>) -> &mut Self {
            self.value = value;
            self
        }
        #[doc = "Sets the value of `value`."]
        pub fn with_value(mut self, value: ::std::option::Option<Any>) -> Self {
            self.value = value;
            self
        }
        #[doc = "Sets the value of `external_value`."]
        pub fn set_external_value(
            &mut self,
            external_value: ::std::option::Option<String>,
        ) -> &mut Self {
            self.external_value = external_value;
            self
        }
        #[doc = "Sets the value of `external_value`."]
        pub fn with_external_value(
            mut self,
            external_value: ::std::option::Option<String>,
        ) -> Self {
            self.external_value = external_value;
            self
        }
    }
    impl ::std::default::Default for Example {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Example {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Example {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Link Object](https://spec.openapis.org/oas/v3.1.0#link-object) (4.8.20).\n"]
    #[derive(Clone, Debug)]
    pub struct Link {
        #[doc = ""]
        pub operation_ref: ::std::option::Option<String>,
        #[doc = ""]
        pub operation_id: ::std::option::Option<String>,
        #[doc = ""]
        pub parameters: ::std::option::Option<::sidex::types::Map<String, Any>>,
        #[doc = ""]
        pub request_body: ::std::option::Option<Any>,
        #[doc = ""]
        pub description: ::std::option::Option<String>,
        #[doc = ""]
        pub server: ::std::option::Option<Server>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Link {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Link",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new(
                    "operation_ref",
                    ::sidex::shape::shape_of::<String>,
                )
                .optional()
                .json_name("operationRef"),
                ::sidex::shape::FieldShape::new("operation_id", ::sidex::shape::shape_of::<String>)
                    .optional()
                    .json_name("operationId"),
                ::sidex::shape::FieldShape::new(
                    "parameters",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, Any>>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new("request_body", ::sidex::shape::shape_of::<Any>)
                    .optional()
                    .json_name("requestBody"),
                ::sidex::shape::FieldShape::new("description", ::sidex::shape::shape_of::<String>)
                    .optional(),
                ::sidex::shape::FieldShape::new("server", ::sidex::shape::shape_of::<Server>)
                    .optional(),
            ])),
        )
        .with_docs("A [Link Object](https://spec.openapis.org/oas/v3.1.0#link-object) (4.8.20).\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for Link {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Link {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.operation_ref
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.operation_id
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.parameters
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.request_body
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.server
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Link {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<String>::None;
            let mut __field_2 = ::std::option::Option::<::sidex::types::Map<String, Any>>::None;
            let mut __field_3 = ::std::option::Option::<Any>::None;
            let mut __field_4 = ::std::option::Option::<String>::None;
            let mut __field_5 = ::std::option::Option::<Server>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <::sidex::types::Map<String, Any> as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 =
                            ::std::option::Option::Some(<Any as ::sidex::Decode>::decode(decoder)?)
                    }
                    4usize => {
                        __field_4 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    5usize => {
                        __field_5 = ::std::option::Option::Some(
                            <Server as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                operation_ref: __field_0,
                operation_id: __field_1,
                parameters: __field_2,
                request_body: __field_3,
                description: __field_4,
                server: __field_5,
            })
        }
    }
    impl Link {
        #[doc = "Creates a new [`Link`]."]
        pub fn new() -> Self {
            Self {
                operation_ref: ::std::default::Default::default(),
                operation_id: ::std::default::Default::default(),
                parameters: ::std::default::Default::default(),
                request_body: ::std::default::Default::default(),
                description: ::std::default::Default::default(),
                server: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `operation_ref`."]
        pub fn set_operation_ref(
            &mut self,
            operation_ref: ::std::option::Option<String>,
        ) -> &mut Self {
            self.operation_ref = operation_ref;
            self
        }
        #[doc = "Sets the value of `operation_ref`."]
        pub fn with_operation_ref(mut self, operation_ref: ::std::option::Option<String>) -> Self {
            self.operation_ref = operation_ref;
            self
        }
        #[doc = "Sets the value of `operation_id`."]
        pub fn set_operation_id(
            &mut self,
            operation_id: ::std::option::Option<String>,
        ) -> &mut Self {
            self.operation_id = operation_id;
            self
        }
        #[doc = "Sets the value of `operation_id`."]
        pub fn with_operation_id(mut self, operation_id: ::std::option::Option<String>) -> Self {
            self.operation_id = operation_id;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn set_parameters(
            &mut self,
            parameters: ::std::option::Option<::sidex::types::Map<String, Any>>,
        ) -> &mut Self {
            self.parameters = parameters;
            self
        }
        #[doc = "Sets the value of `parameters`."]
        pub fn with_parameters(
            mut self,
            parameters: ::std::option::Option<::sidex::types::Map<String, Any>>,
        ) -> Self {
            self.parameters = parameters;
            self
        }
        #[doc = "Sets the value of `request_body`."]
        pub fn set_request_body(&mut self, request_body: ::std::option::Option<Any>) -> &mut Self {
            self.request_body = request_body;
            self
        }
        #[doc = "Sets the value of `request_body`."]
        pub fn with_request_body(mut self, request_body: ::std::option::Option<Any>) -> Self {
            self.request_body = request_body;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(&mut self, description: ::std::option::Option<String>) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<String>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `server`."]
        pub fn set_server(&mut self, server: ::std::option::Option<Server>) -> &mut Self {
            self.server = server;
            self
        }
        #[doc = "Sets the value of `server`."]
        pub fn with_server(mut self, server: ::std::option::Option<Server>) -> Self {
            self.server = server;
            self
        }
    }
    impl ::std::default::Default for Link {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Link {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Link {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Header Object](https://spec.openapis.org/oas/v3.1.0#header-object) (4.8.21).\n"]
    #[derive(Clone, Debug)]
    pub struct Header {
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub required: ::std::option::Option<bool>,
        #[doc = ""]
        pub deprecated: ::std::option::Option<bool>,
        #[doc = ""]
        pub allow_empty_value: ::std::option::Option<bool>,
        #[doc = ""]
        pub style: ::std::option::Option<String>,
        #[doc = ""]
        pub explode: ::std::option::Option<bool>,
        #[doc = ""]
        pub allow_reserved: ::std::option::Option<bool>,
        #[doc = ""]
        pub schema: ::std::option::Option<crate::schema::SchemaObject>,
        #[doc = ""]
        pub example: ::std::option::Option<Any>,
        #[doc = ""]
        pub examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        #[doc = ""]
        pub content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Header {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Header",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new(
                    "description",
                    ::sidex::shape::shape_of::<Markdown>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new("required", ::sidex::shape::shape_of::<bool>)
                    .optional(),
                ::sidex::shape::FieldShape::new("deprecated", ::sidex::shape::shape_of::<bool>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "allow_empty_value",
                    ::sidex::shape::shape_of::<bool>,
                )
                .optional()
                .json_name("allowEmptyValue"),
                ::sidex::shape::FieldShape::new("style", ::sidex::shape::shape_of::<String>)
                    .optional(),
                ::sidex::shape::FieldShape::new("explode", ::sidex::shape::shape_of::<bool>)
                    .optional(),
                ::sidex::shape::FieldShape::new("allow_reserved", ::sidex::shape::shape_of::<bool>)
                    .optional()
                    .json_name("allowReserved"),
                ::sidex::shape::FieldShape::new(
                    "schema",
                    ::sidex::shape::shape_of::<crate::schema::SchemaObject>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new("example", ::sidex::shape::shape_of::<Any>)
                    .optional(),
                ::sidex::shape::FieldShape::new(
                    "examples",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, MaybeRef<Example>>>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "content",
                    ::sidex::shape::shape_of::<::sidex::types::Map<String, MediaType>>,
                )
                .optional(),
            ])),
        )
        .with_docs(
            "A [Header Object](https://spec.openapis.org/oas/v3.1.0#header-object) (4.8.21).\n",
        );
    }
    #[automatically_derived]
    impl ::sidex::Encode for Header {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Header {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                1usize => {
                    self.required
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.deprecated
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.allow_empty_value
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.style
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.explode
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.allow_reserved
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                7usize => {
                    self.schema
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                8usize => {
                    self.example
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                9usize => {
                    self.examples
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                10usize => {
                    self.content
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Header {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<Markdown>::None;
            let mut __field_1 = ::std::option::Option::<bool>::None;
            let mut __field_2 = ::std::option::Option::<bool>::None;
            let mut __field_3 = ::std::option::Option::<bool>::None;
            let mut __field_4 = ::std::option::Option::<String>::None;
            let mut __field_5 = ::std::option::Option::<bool>::None;
            let mut __field_6 = ::std::option::Option::<bool>::None;
            let mut __field_7 = ::std::option::Option::<crate::schema::SchemaObject>::None;
            let mut __field_8 = ::std::option::Option::<Any>::None;
            let mut __field_9 =
                ::std::option::Option::<::sidex::types::Map<String, MaybeRef<Example>>>::None;
            let mut __field_10 =
                ::std::option::Option::<::sidex::types::Map<String, MediaType>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    2usize => {
                        __field_2 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    3usize => {
                        __field_3 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    4usize => {
                        __field_4 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    5usize => {
                        __field_5 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    6usize => {
                        __field_6 =
                            ::std::option::Option::Some(<bool as ::sidex::Decode>::decode(decoder)?)
                    }
                    7usize => {
                        __field_7 = ::std::option::Option::Some(
                            <crate::schema::SchemaObject as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    8usize => {
                        __field_8 =
                            ::std::option::Option::Some(<Any as ::sidex::Decode>::decode(decoder)?)
                    }
                    9usize => {
                        __field_9 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MaybeRef<Example>,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    10usize => {
                        __field_10 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            MediaType,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                description: __field_0,
                required: __field_1,
                deprecated: __field_2,
                allow_empty_value: __field_3,
                style: __field_4,
                explode: __field_5,
                allow_reserved: __field_6,
                schema: __field_7,
                example: __field_8,
                examples: __field_9,
                content: __field_10,
            })
        }
    }
    impl Header {
        #[doc = "Creates a new [`Header`]."]
        pub fn new() -> Self {
            Self {
                description: ::std::default::Default::default(),
                required: ::std::default::Default::default(),
                deprecated: ::std::default::Default::default(),
                allow_empty_value: ::std::default::Default::default(),
                style: ::std::default::Default::default(),
                explode: ::std::default::Default::default(),
                allow_reserved: ::std::default::Default::default(),
                schema: ::std::default::Default::default(),
                example: ::std::default::Default::default(),
                examples: ::std::default::Default::default(),
                content: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `required`."]
        pub fn set_required(&mut self, required: ::std::option::Option<bool>) -> &mut Self {
            self.required = required;
            self
        }
        #[doc = "Sets the value of `required`."]
        pub fn with_required(mut self, required: ::std::option::Option<bool>) -> Self {
            self.required = required;
            self
        }
        #[doc = "Sets the value of `deprecated`."]
        pub fn set_deprecated(&mut self, deprecated: ::std::option::Option<bool>) -> &mut Self {
            self.deprecated = deprecated;
            self
        }
        #[doc = "Sets the value of `deprecated`."]
        pub fn with_deprecated(mut self, deprecated: ::std::option::Option<bool>) -> Self {
            self.deprecated = deprecated;
            self
        }
        #[doc = "Sets the value of `allow_empty_value`."]
        pub fn set_allow_empty_value(
            &mut self,
            allow_empty_value: ::std::option::Option<bool>,
        ) -> &mut Self {
            self.allow_empty_value = allow_empty_value;
            self
        }
        #[doc = "Sets the value of `allow_empty_value`."]
        pub fn with_allow_empty_value(
            mut self,
            allow_empty_value: ::std::option::Option<bool>,
        ) -> Self {
            self.allow_empty_value = allow_empty_value;
            self
        }
        #[doc = "Sets the value of `style`."]
        pub fn set_style(&mut self, style: ::std::option::Option<String>) -> &mut Self {
            self.style = style;
            self
        }
        #[doc = "Sets the value of `style`."]
        pub fn with_style(mut self, style: ::std::option::Option<String>) -> Self {
            self.style = style;
            self
        }
        #[doc = "Sets the value of `explode`."]
        pub fn set_explode(&mut self, explode: ::std::option::Option<bool>) -> &mut Self {
            self.explode = explode;
            self
        }
        #[doc = "Sets the value of `explode`."]
        pub fn with_explode(mut self, explode: ::std::option::Option<bool>) -> Self {
            self.explode = explode;
            self
        }
        #[doc = "Sets the value of `allow_reserved`."]
        pub fn set_allow_reserved(
            &mut self,
            allow_reserved: ::std::option::Option<bool>,
        ) -> &mut Self {
            self.allow_reserved = allow_reserved;
            self
        }
        #[doc = "Sets the value of `allow_reserved`."]
        pub fn with_allow_reserved(mut self, allow_reserved: ::std::option::Option<bool>) -> Self {
            self.allow_reserved = allow_reserved;
            self
        }
        #[doc = "Sets the value of `schema`."]
        pub fn set_schema(
            &mut self,
            schema: ::std::option::Option<crate::schema::SchemaObject>,
        ) -> &mut Self {
            self.schema = schema;
            self
        }
        #[doc = "Sets the value of `schema`."]
        pub fn with_schema(
            mut self,
            schema: ::std::option::Option<crate::schema::SchemaObject>,
        ) -> Self {
            self.schema = schema;
            self
        }
        #[doc = "Sets the value of `example`."]
        pub fn set_example(&mut self, example: ::std::option::Option<Any>) -> &mut Self {
            self.example = example;
            self
        }
        #[doc = "Sets the value of `example`."]
        pub fn with_example(mut self, example: ::std::option::Option<Any>) -> Self {
            self.example = example;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn set_examples(
            &mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> &mut Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `examples`."]
        pub fn with_examples(
            mut self,
            examples: ::std::option::Option<::sidex::types::Map<String, MaybeRef<Example>>>,
        ) -> Self {
            self.examples = examples;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn set_content(
            &mut self,
            content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
        ) -> &mut Self {
            self.content = content;
            self
        }
        #[doc = "Sets the value of `content`."]
        pub fn with_content(
            mut self,
            content: ::std::option::Option<::sidex::types::Map<String, MediaType>>,
        ) -> Self {
            self.content = content;
            self
        }
    }
    impl ::std::default::Default for Header {
        fn default() -> Self {
            Self::new()
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Header {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Header {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Tag Object](https://spec.openapis.org/oas/v3.1.0#tag-object) (4.8.22).\n"]
    #[derive(Clone, Debug)]
    pub struct Tag {
        #[doc = ""]
        pub name: String,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub external_docs: ::std::option::Option<ExternalDocumentation>,
        #[doc = ""]
        pub display_name: ::std::option::Option<String>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Tag {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::Tag",
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                ::sidex::shape::FieldShape::new("name", ::sidex::shape::shape_of::<String>),
                ::sidex::shape::FieldShape::new(
                    "description",
                    ::sidex::shape::shape_of::<Markdown>,
                )
                .optional(),
                ::sidex::shape::FieldShape::new(
                    "external_docs",
                    ::sidex::shape::shape_of::<ExternalDocumentation>,
                )
                .optional()
                .json_name("externalDocs"),
                ::sidex::shape::FieldShape::new("display_name", ::sidex::shape::shape_of::<String>)
                    .with_attrs(&[::sidex::shape::Attr::List {
                        path: "json",
                        args: &[::sidex::shape::Attr::Assign {
                            path: "name",
                            value: ::sidex::shape::AttrValue::String("x-displayName"),
                        }],
                    }])
                    .optional()
                    .json_name("x-displayName"),
            ])),
        )
        .with_docs("A [Tag Object](https://spec.openapis.org/oas/v3.1.0#tag-object) (4.8.22).\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for Tag {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Tag {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.name)),
                1usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.external_docs
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.display_name
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Tag {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<Markdown>::None;
            let mut __field_2 = ::std::option::Option::<ExternalDocumentation>::None;
            let mut __field_3 = ::std::option::Option::<String>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <ExternalDocumentation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                name: __field_0.ok_or_else(|| ::sidex::DecodeError::new("missing field `name`"))?,
                description: __field_1,
                external_docs: __field_2,
                display_name: __field_3,
            })
        }
    }
    impl Tag {
        #[doc = "Creates a new [`Tag`]."]
        pub fn new(name: impl ::std::convert::Into<String>) -> Self {
            Self {
                name: name.into(),
                description: ::std::default::Default::default(),
                external_docs: ::std::default::Default::default(),
                display_name: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `name`."]
        pub fn set_name(&mut self, name: impl ::std::convert::Into<String>) -> &mut Self {
            self.name = name.into();
            self
        }
        #[doc = "Sets the value of `name`."]
        pub fn with_name(mut self, name: impl ::std::convert::Into<String>) -> Self {
            self.name = name.into();
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `external_docs`."]
        pub fn set_external_docs(
            &mut self,
            external_docs: ::std::option::Option<ExternalDocumentation>,
        ) -> &mut Self {
            self.external_docs = external_docs;
            self
        }
        #[doc = "Sets the value of `external_docs`."]
        pub fn with_external_docs(
            mut self,
            external_docs: ::std::option::Option<ExternalDocumentation>,
        ) -> Self {
            self.external_docs = external_docs;
            self
        }
        #[doc = "Sets the value of `display_name`."]
        pub fn set_display_name(
            &mut self,
            display_name: ::std::option::Option<String>,
        ) -> &mut Self {
            self.display_name = display_name;
            self
        }
        #[doc = "Sets the value of `display_name`."]
        pub fn with_display_name(mut self, display_name: ::std::option::Option<String>) -> Self {
            self.display_name = display_name;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Tag {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Tag {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Reference Object](https://spec.openapis.org/oas/v3.1.0#reference-object) (4.8.23).\n"]
    #[derive(Clone, Debug)]
    pub struct Reference {
        #[doc = ""]
        pub reference: String,
        #[doc = ""]
        pub summary: ::std::option::Option<String>,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Reference {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::Reference" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("reference" , :: sidex :: shape :: shape_of :: < String > ,) . with_attrs (& [:: sidex :: shape :: Attr :: List { path : "json" , args : & [:: sidex :: shape :: Attr :: Assign { path : "name" , value : :: sidex :: shape :: AttrValue :: String ("$ref") }] }]) . json_name ("$ref") , :: sidex :: shape :: FieldShape :: new ("summary" , :: sidex :: shape :: shape_of :: < String > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("description" , :: sidex :: shape :: shape_of :: < Markdown > ,) . optional ()]))) . with_docs ("A [Reference Object](https://spec.openapis.org/oas/v3.1.0#reference-object) (4.8.23).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for Reference {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Reference {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.reference)),
                1usize => {
                    self.summary
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Reference {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<String>::None;
            let mut __field_2 = ::std::option::Option::<Markdown>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                reference: __field_0
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `$ref`"))?,
                summary: __field_1,
                description: __field_2,
            })
        }
    }
    impl Reference {
        #[doc = "Creates a new [`Reference`]."]
        pub fn new(reference: impl ::std::convert::Into<String>) -> Self {
            Self {
                reference: reference.into(),
                summary: ::std::default::Default::default(),
                description: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `reference`."]
        pub fn set_reference(&mut self, reference: impl ::std::convert::Into<String>) -> &mut Self {
            self.reference = reference.into();
            self
        }
        #[doc = "Sets the value of `reference`."]
        pub fn with_reference(mut self, reference: impl ::std::convert::Into<String>) -> Self {
            self.reference = reference.into();
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn set_summary(&mut self, summary: ::std::option::Option<String>) -> &mut Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `summary`."]
        pub fn with_summary(mut self, summary: ::std::option::Option<String>) -> Self {
            self.summary = summary;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Reference {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Reference {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Discriminator Object](https://spec.openapis.org/oas/v3.1.0#discriminator-object) (4.8.25).\n"]
    #[derive(Clone, Debug)]
    pub struct Discriminator {
        #[doc = ""]
        pub property_name: String,
        #[doc = ""]
        pub mapping: ::std::option::Option<::sidex::types::Map<String, String>>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for Discriminator {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::Discriminator" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("property_name" , :: sidex :: shape :: shape_of :: < String > ,) . json_name ("propertyName") , :: sidex :: shape :: FieldShape :: new ("mapping" , :: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , String , > > ,) . optional ()]))) . with_docs ("A [Discriminator Object](https://spec.openapis.org/oas/v3.1.0#discriminator-object) (4.8.25).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for Discriminator {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for Discriminator {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.property_name)),
                1usize => {
                    self.mapping
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for Discriminator {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<::sidex::types::Map<String, String>>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(<::sidex::types::Map<
                            String,
                            String,
                        > as ::sidex::Decode>::decode(
                            decoder
                        )?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                property_name: __field_0
                    .ok_or_else(|| ::sidex::DecodeError::new("missing field `propertyName`"))?,
                mapping: __field_1,
            })
        }
    }
    impl Discriminator {
        #[doc = "Creates a new [`Discriminator`]."]
        pub fn new(property_name: impl ::std::convert::Into<String>) -> Self {
            Self {
                property_name: property_name.into(),
                mapping: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `property_name`."]
        pub fn set_property_name(
            &mut self,
            property_name: impl ::std::convert::Into<String>,
        ) -> &mut Self {
            self.property_name = property_name.into();
            self
        }
        #[doc = "Sets the value of `property_name`."]
        pub fn with_property_name(
            mut self,
            property_name: impl ::std::convert::Into<String>,
        ) -> Self {
            self.property_name = property_name.into();
            self
        }
        #[doc = "Sets the value of `mapping`."]
        pub fn set_mapping(
            &mut self,
            mapping: ::std::option::Option<::sidex::types::Map<String, String>>,
        ) -> &mut Self {
            self.mapping = mapping;
            self
        }
        #[doc = "Sets the value of `mapping`."]
        pub fn with_mapping(
            mut self,
            mapping: ::std::option::Option<::sidex::types::Map<String, String>>,
        ) -> Self {
            self.mapping = mapping;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for Discriminator {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for Discriminator {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "An [XML Object](https://spec.openapis.org/oas/v3.1.0#xml-object) (4.8.26).\n"]
    #[derive(Clone, Debug)]
    pub struct XmlObject(pub(crate) Any);
    impl ::std::convert::From<XmlObject> for Any {
        fn from(wrapped: XmlObject) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for XmlObject {
        const SHAPE: &'static ::sidex::Shape = &::sidex::Shape::new(
            "::openapi::openapi::XmlObject",
            ::sidex::shape::ShapeKind::Wrapper(::sidex::shape::shape_of::<Any>),
        )
        .with_docs("An [XML Object](https://spec.openapis.org/oas/v3.1.0#xml-object) (4.8.26).\n");
    }
    #[automatically_derived]
    impl ::sidex::Encode for XmlObject {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for XmlObject {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(<Any as ::sidex::Decode>::decode(decoder)?))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for XmlObject {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for XmlObject {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Security Scheme Object](https://spec.openapis.org/oas/v3.1.0#security-scheme-object) (4.8.27).\n"]
    #[derive(Clone, Debug)]
    pub struct SecurityScheme {
        #[doc = ""]
        pub ty: String,
        #[doc = ""]
        pub description: ::std::option::Option<Markdown>,
        #[doc = ""]
        pub name: ::std::option::Option<String>,
        #[doc = ""]
        pub location: ::std::option::Option<ParameterLocation>,
        #[doc = ""]
        pub scheme: ::std::option::Option<String>,
        #[doc = ""]
        pub bearer_format: ::std::option::Option<String>,
        #[doc = ""]
        pub flows: ::std::option::Option<Any>,
        #[doc = ""]
        pub open_id_connect_url: ::std::option::Option<Url>,
    }
    #[automatically_derived]
    impl ::sidex::Shaped for SecurityScheme {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::SecurityScheme" , :: sidex :: shape :: ShapeKind :: Record (:: sidex :: shape :: RecordShape :: new (& [:: sidex :: shape :: FieldShape :: new ("ty" , :: sidex :: shape :: shape_of :: < String > ,) . with_attrs (& [:: sidex :: shape :: Attr :: List { path : "json" , args : & [:: sidex :: shape :: Attr :: Assign { path : "name" , value : :: sidex :: shape :: AttrValue :: String ("type") }] }]) . json_name ("type") , :: sidex :: shape :: FieldShape :: new ("description" , :: sidex :: shape :: shape_of :: < Markdown > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("name" , :: sidex :: shape :: shape_of :: < String > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("location" , :: sidex :: shape :: shape_of :: < ParameterLocation > ,) . with_attrs (& [:: sidex :: shape :: Attr :: List { path : "json" , args : & [:: sidex :: shape :: Attr :: Assign { path : "name" , value : :: sidex :: shape :: AttrValue :: String ("in") }] }]) . optional () . json_name ("in") , :: sidex :: shape :: FieldShape :: new ("scheme" , :: sidex :: shape :: shape_of :: < String > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("bearer_format" , :: sidex :: shape :: shape_of :: < String > ,) . optional () . json_name ("bearerFormat") , :: sidex :: shape :: FieldShape :: new ("flows" , :: sidex :: shape :: shape_of :: < Any > ,) . optional () , :: sidex :: shape :: FieldShape :: new ("open_id_connect_url" , :: sidex :: shape :: shape_of :: < Url > ,) . optional () . json_name ("openIdConnectUrl")]))) . with_docs ("A [Security Scheme Object](https://spec.openapis.org/oas/v3.1.0#security-scheme-object) (4.8.27).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for SecurityScheme {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::View::Record(self)
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::encode::RecordView for SecurityScheme {
        fn shape(&self) -> &'static ::sidex::Shape {
            <Self as ::sidex::Shaped>::SHAPE
        }
        fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
            match index {
                0usize => ::std::option::Option::Some(::sidex::Encode::encode(&self.ty)),
                1usize => {
                    self.description
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                2usize => {
                    self.name
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                3usize => {
                    self.location
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                4usize => {
                    self.scheme
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                5usize => {
                    self.bearer_format
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                6usize => {
                    self.flows
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                7usize => {
                    self.open_id_connect_url
                        .as_ref()
                        .map(|value| ::sidex::Encode::encode(value))
                }
                _ => ::std::option::Option::None,
            }
        }
    }
    #[automatically_derived]
    #[allow(deprecated)]
    impl ::sidex::Decode for SecurityScheme {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            let mut __field_0 = ::std::option::Option::<String>::None;
            let mut __field_1 = ::std::option::Option::<Markdown>::None;
            let mut __field_2 = ::std::option::Option::<String>::None;
            let mut __field_3 = ::std::option::Option::<ParameterLocation>::None;
            let mut __field_4 = ::std::option::Option::<String>::None;
            let mut __field_5 = ::std::option::Option::<String>::None;
            let mut __field_6 = ::std::option::Option::<Any>::None;
            let mut __field_7 = ::std::option::Option::<Url>::None;
            decoder.record(<Self as ::sidex::Shaped>::SHAPE, &mut |index, decoder| {
                match index {
                    0usize => {
                        __field_0 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    1usize => {
                        __field_1 = ::std::option::Option::Some(
                            <Markdown as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    2usize => {
                        __field_2 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    3usize => {
                        __field_3 = ::std::option::Option::Some(
                            <ParameterLocation as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    4usize => {
                        __field_4 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    5usize => {
                        __field_5 = ::std::option::Option::Some(
                            <String as ::sidex::Decode>::decode(decoder)?,
                        )
                    }
                    6usize => {
                        __field_6 =
                            ::std::option::Option::Some(<Any as ::sidex::Decode>::decode(decoder)?)
                    }
                    7usize => {
                        __field_7 =
                            ::std::option::Option::Some(<Url as ::sidex::Decode>::decode(decoder)?)
                    }
                    _ => {}
                }
                ::std::result::Result::Ok(())
            })?;
            ::std::result::Result::Ok(Self {
                ty: __field_0.ok_or_else(|| ::sidex::DecodeError::new("missing field `type`"))?,
                description: __field_1,
                name: __field_2,
                location: __field_3,
                scheme: __field_4,
                bearer_format: __field_5,
                flows: __field_6,
                open_id_connect_url: __field_7,
            })
        }
    }
    impl SecurityScheme {
        #[doc = "Creates a new [`SecurityScheme`]."]
        pub fn new(ty: impl ::std::convert::Into<String>) -> Self {
            Self {
                ty: ty.into(),
                description: ::std::default::Default::default(),
                name: ::std::default::Default::default(),
                location: ::std::default::Default::default(),
                scheme: ::std::default::Default::default(),
                bearer_format: ::std::default::Default::default(),
                flows: ::std::default::Default::default(),
                open_id_connect_url: ::std::default::Default::default(),
            }
        }
        #[doc = "Sets the value of `ty`."]
        pub fn set_ty(&mut self, ty: impl ::std::convert::Into<String>) -> &mut Self {
            self.ty = ty.into();
            self
        }
        #[doc = "Sets the value of `ty`."]
        pub fn with_ty(mut self, ty: impl ::std::convert::Into<String>) -> Self {
            self.ty = ty.into();
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn set_description(
            &mut self,
            description: ::std::option::Option<Markdown>,
        ) -> &mut Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `description`."]
        pub fn with_description(mut self, description: ::std::option::Option<Markdown>) -> Self {
            self.description = description;
            self
        }
        #[doc = "Sets the value of `name`."]
        pub fn set_name(&mut self, name: ::std::option::Option<String>) -> &mut Self {
            self.name = name;
            self
        }
        #[doc = "Sets the value of `name`."]
        pub fn with_name(mut self, name: ::std::option::Option<String>) -> Self {
            self.name = name;
            self
        }
        #[doc = "Sets the value of `location`."]
        pub fn set_location(
            &mut self,
            location: ::std::option::Option<ParameterLocation>,
        ) -> &mut Self {
            self.location = location;
            self
        }
        #[doc = "Sets the value of `location`."]
        pub fn with_location(mut self, location: ::std::option::Option<ParameterLocation>) -> Self {
            self.location = location;
            self
        }
        #[doc = "Sets the value of `scheme`."]
        pub fn set_scheme(&mut self, scheme: ::std::option::Option<String>) -> &mut Self {
            self.scheme = scheme;
            self
        }
        #[doc = "Sets the value of `scheme`."]
        pub fn with_scheme(mut self, scheme: ::std::option::Option<String>) -> Self {
            self.scheme = scheme;
            self
        }
        #[doc = "Sets the value of `bearer_format`."]
        pub fn set_bearer_format(
            &mut self,
            bearer_format: ::std::option::Option<String>,
        ) -> &mut Self {
            self.bearer_format = bearer_format;
            self
        }
        #[doc = "Sets the value of `bearer_format`."]
        pub fn with_bearer_format(mut self, bearer_format: ::std::option::Option<String>) -> Self {
            self.bearer_format = bearer_format;
            self
        }
        #[doc = "Sets the value of `flows`."]
        pub fn set_flows(&mut self, flows: ::std::option::Option<Any>) -> &mut Self {
            self.flows = flows;
            self
        }
        #[doc = "Sets the value of `flows`."]
        pub fn with_flows(mut self, flows: ::std::option::Option<Any>) -> Self {
            self.flows = flows;
            self
        }
        #[doc = "Sets the value of `open_id_connect_url`."]
        pub fn set_open_id_connect_url(
            &mut self,
            open_id_connect_url: ::std::option::Option<Url>,
        ) -> &mut Self {
            self.open_id_connect_url = open_id_connect_url;
            self
        }
        #[doc = "Sets the value of `open_id_connect_url`."]
        pub fn with_open_id_connect_url(
            mut self,
            open_id_connect_url: ::std::option::Option<Url>,
        ) -> Self {
            self.open_id_connect_url = open_id_connect_url;
            self
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for SecurityScheme {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for SecurityScheme {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
    #[doc = "A [Security Requirement Object](https://spec.openapis.org/oas/v3.1.0#security-requirement-object) (4.8.30).\n"]
    #[derive(Clone, Debug)]
    pub struct SecurityRequirement(pub(crate) ::sidex::types::Map<String, Vec<String>>);
    impl ::std::convert::From<SecurityRequirement> for ::sidex::types::Map<String, Vec<String>> {
        fn from(wrapped: SecurityRequirement) -> Self {
            wrapped.0
        }
    }
    #[automatically_derived]
    impl ::sidex::Shaped for SecurityRequirement {
        const SHAPE : & 'static :: sidex :: Shape = & :: sidex :: Shape :: new ("::openapi::openapi::SecurityRequirement" , :: sidex :: shape :: ShapeKind :: Wrapper (:: sidex :: shape :: shape_of :: < :: sidex :: types :: Map < String , Vec < String , > , > >)) . with_docs ("A [Security Requirement Object](https://spec.openapis.org/oas/v3.1.0#security-requirement-object) (4.8.30).\n") ;
    }
    #[automatically_derived]
    impl ::sidex::Encode for SecurityRequirement {
        fn encode(&self) -> ::sidex::View<'_> {
            ::sidex::Encode::encode(&self.0)
        }
    }
    #[automatically_derived]
    impl ::sidex::Decode for SecurityRequirement {
        fn decode(
            decoder: &mut dyn ::sidex::Decoder,
        ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
            ::std::result::Result::Ok(Self(
                <::sidex::types::Map<String, Vec<String>> as ::sidex::Decode>::decode(decoder)?,
            ))
        }
    }
    #[automatically_derived]
    impl ::serde::Serialize for SecurityRequirement {
        fn serialize<__S: ::serde::Serializer>(
            &self,
            serializer: __S,
        ) -> ::std::result::Result<__S::Ok, __S::Error> {
            ::sidex::serde::serialize(self, serializer)
        }
    }
    #[automatically_derived]
    impl<'de> ::serde::Deserialize<'de> for SecurityRequirement {
        fn deserialize<__D: ::serde::Deserializer<'de>>(
            deserializer: __D,
        ) -> ::std::result::Result<Self, __D::Error> {
            ::sidex::serde::deserialize(deserializer)
        }
    }
}
