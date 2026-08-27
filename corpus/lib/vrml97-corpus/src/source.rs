//! Importer-private VRML97 source identity observation.
//!
//! This module deliberately observes only declaration identity and scope. It
//! does not interpret node fields, instantiate prototypes, execute routes, or
//! create prepared geometry.

use crate::{Vrml97SourceSpan, Vrml97SyntaxDocument, Vrml97Token, Vrml97TokenKind};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Vrml97SourceScopeId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Vrml97SourceNodeId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Vrml97SourceReferenceId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Vrml97SourceRouteId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Vrml97SourcePrototypeId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Vrml97SourcePrototypeInstanceId(pub u32);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97SourceDefinition {
    pub id: Vrml97SourceNodeId,
    pub scope: Vrml97SourceScopeId,
    pub name: String,
    pub node_type: String,
    pub source_order: usize,
    pub span: Vrml97SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97SourceReference {
    pub id: Vrml97SourceReferenceId,
    pub scope: Vrml97SourceScopeId,
    pub name: String,
    pub target: Vrml97SourceNodeId,
    pub source_order: usize,
    pub span: Vrml97SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97SourceRouteEndpoint {
    pub node_name: String,
    pub event_name: String,
    pub target: Vrml97SourceNodeId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97SourceRoute {
    pub id: Vrml97SourceRouteId,
    pub scope: Vrml97SourceScopeId,
    pub from: Vrml97SourceRouteEndpoint,
    pub to: Vrml97SourceRouteEndpoint,
    pub source_order: usize,
    pub span: Vrml97SourceSpan,
    /// Routes are retained source declarations. This slice never executes one.
    pub executed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97PrototypeDeclaration {
    pub id: Vrml97SourcePrototypeId,
    pub declaration_scope: Vrml97SourceScopeId,
    pub body_scope: Option<Vrml97SourceScopeId>,
    pub name: String,
    pub external: bool,
    /// Ordered source URL alternatives. Retained but never fetched or resolved.
    pub external_urls: Vec<String>,
    pub source_order: usize,
    pub available_after: usize,
    pub span: Vrml97SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97PrototypeInstance {
    pub id: Vrml97SourcePrototypeInstanceId,
    pub scope: Vrml97SourceScopeId,
    pub prototype: Vrml97SourcePrototypeId,
    pub name: String,
    pub source_order: usize,
    pub span: Vrml97SourceSpan,
    /// Prototype instances are retained but never expanded by this slice.
    pub expanded: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97SourceIdentityReport {
    pub scopes: usize,
    pub definitions: usize,
    pub references: usize,
    pub routes: usize,
    pub prototypes: usize,
    pub external_prototypes: usize,
    pub prototype_instances: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vrml97SourceIdentityObservation {
    pub definitions: Vec<Vrml97SourceDefinition>,
    pub references: Vec<Vrml97SourceReference>,
    pub routes: Vec<Vrml97SourceRoute>,
    pub prototypes: Vec<Vrml97PrototypeDeclaration>,
    pub prototype_instances: Vec<Vrml97PrototypeInstance>,
    pub report: Vrml97SourceIdentityReport,
    pub fingerprint: String,
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Vrml97SourceIdentityError {
    #[error("malformed VRML97 {declaration} declaration at token {token_index}")]
    MalformedDeclaration {
        declaration: &'static str,
        token_index: usize,
    },
    #[error("unresolved VRML97 USE `{name}` in source scope {scope:?}")]
    UnresolvedReference {
        scope: Vrml97SourceScopeId,
        name: String,
    },
    #[error("unresolved VRML97 ROUTE endpoint `{endpoint}` in source scope {scope:?}")]
    UnresolvedRouteEndpoint {
        scope: Vrml97SourceScopeId,
        endpoint: String,
    },
    #[error("recursive VRML97 prototype `{name}` at token {token_index}")]
    RecursivePrototype { name: String, token_index: usize },
    #[error("duplicate VRML97 prototype `{name}` in source scope {scope:?}")]
    DuplicatePrototype {
        scope: Vrml97SourceScopeId,
        name: String,
    },
    #[error("VRML97 source identity count exceeds the u32 identity range")]
    IdentityOverflow,
}

#[derive(Clone, Copy, Debug)]
struct ScopeRange {
    id: Vrml97SourceScopeId,
    parent: Vrml97SourceScopeId,
    start: usize,
    end: usize,
}

pub fn observe_vrml97_source_identities(
    document: &Vrml97SyntaxDocument,
) -> Result<Vrml97SourceIdentityObservation, Vrml97SourceIdentityError> {
    let tokens = &document.tokens;
    let (scope_ranges, prototypes) = collect_prototype_scopes(tokens)?;
    let token_scopes = assign_token_scopes(tokens.len(), &scope_ranges);

    let mut definitions = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("DEF") {
            continue;
        }
        let name = identifier_at(tokens, index + 1, "DEF", index)?;
        let node_type = identifier_at(tokens, index + 2, "DEF", index)?;
        if !matches!(
            tokens.get(index + 3).map(|token| &token.kind),
            Some(Vrml97TokenKind::LeftBrace)
        ) {
            return Err(Vrml97SourceIdentityError::MalformedDeclaration {
                declaration: "DEF",
                token_index: index,
            });
        }
        let scope = token_scopes[index];
        let id = Vrml97SourceNodeId(
            u32::try_from(definitions.len())
                .map_err(|_| Vrml97SourceIdentityError::IdentityOverflow)?,
        );
        definitions.push(Vrml97SourceDefinition {
            id,
            scope,
            name: name.to_owned(),
            node_type: node_type.to_owned(),
            source_order: index,
            span: span_through(tokens, index, index + 2),
        });
    }

    let mut references = Vec::new();
    let mut routes = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        match token.kind.identifier() {
            Some("USE") => {
                let name = identifier_at(tokens, index + 1, "USE", index)?;
                let scope = token_scopes[index];
                let target =
                    resolve_definition(&definitions, scope, name, index).ok_or_else(|| {
                        Vrml97SourceIdentityError::UnresolvedReference {
                            scope,
                            name: name.to_owned(),
                        }
                    })?;
                references.push(Vrml97SourceReference {
                    id: Vrml97SourceReferenceId(
                        u32::try_from(references.len())
                            .map_err(|_| Vrml97SourceIdentityError::IdentityOverflow)?,
                    ),
                    scope,
                    name: name.to_owned(),
                    target,
                    source_order: index,
                    span: span_through(tokens, index, index + 1),
                });
            }
            Some("ROUTE") => {
                let from = identifier_at(tokens, index + 1, "ROUTE", index)?;
                if identifier_at(tokens, index + 2, "ROUTE", index)? != "TO" {
                    return Err(Vrml97SourceIdentityError::MalformedDeclaration {
                        declaration: "ROUTE",
                        token_index: index,
                    });
                }
                let to = identifier_at(tokens, index + 3, "ROUTE", index)?;
                let scope = token_scopes[index];
                let from = resolve_route_endpoint(from, index, scope, &definitions)?;
                let to = resolve_route_endpoint(to, index, scope, &definitions)?;
                routes.push(Vrml97SourceRoute {
                    id: Vrml97SourceRouteId(
                        u32::try_from(routes.len())
                            .map_err(|_| Vrml97SourceIdentityError::IdentityOverflow)?,
                    ),
                    scope,
                    from,
                    to,
                    source_order: index,
                    span: span_through(tokens, index, index + 3),
                    executed: false,
                });
            }
            _ => {}
        }
    }

    let mut prototype_instances = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        let Some(name) = token.kind.identifier() else {
            continue;
        };
        if !matches!(
            tokens.get(index + 1).map(|token| &token.kind),
            Some(Vrml97TokenKind::LeftBrace)
        ) {
            continue;
        }
        let scope = token_scopes[index];
        if enclosing_prototype_named(&prototypes, &scope_ranges, scope, name) {
            return Err(Vrml97SourceIdentityError::RecursivePrototype {
                name: name.to_owned(),
                token_index: index,
            });
        }
        let Some(prototype) = resolve_prototype(&prototypes, &scope_ranges, scope, name, index)
        else {
            continue;
        };
        prototype_instances.push(Vrml97PrototypeInstance {
            id: Vrml97SourcePrototypeInstanceId(
                u32::try_from(prototype_instances.len())
                    .map_err(|_| Vrml97SourceIdentityError::IdentityOverflow)?,
            ),
            scope,
            prototype: prototype.id,
            name: name.to_owned(),
            source_order: index,
            span: token.span,
            expanded: false,
        });
    }

    let report = Vrml97SourceIdentityReport {
        scopes: scope_ranges.len() + 1,
        definitions: definitions.len(),
        references: references.len(),
        routes: routes.len(),
        prototypes: prototypes
            .iter()
            .filter(|prototype| !prototype.external)
            .count(),
        external_prototypes: prototypes
            .iter()
            .filter(|prototype| prototype.external)
            .count(),
        prototype_instances: prototype_instances.len(),
    };
    let fingerprint = identity_fingerprint(
        &document.source_fingerprint,
        &definitions,
        &references,
        &routes,
        &prototypes,
        &prototype_instances,
    );

    Ok(Vrml97SourceIdentityObservation {
        definitions,
        references,
        routes,
        prototypes,
        prototype_instances,
        report,
        fingerprint,
    })
}

fn collect_prototype_scopes(
    tokens: &[Vrml97Token],
) -> Result<(Vec<ScopeRange>, Vec<Vrml97PrototypeDeclaration>), Vrml97SourceIdentityError> {
    let mut ranges = Vec::new();
    let mut prototypes: Vec<Vrml97PrototypeDeclaration> = Vec::new();
    let mut next_scope = 1u32;
    for (index, token) in tokens.iter().enumerate() {
        let Some(keyword) = token.kind.identifier() else {
            continue;
        };
        if keyword != "PROTO" && keyword != "EXTERNPROTO" {
            continue;
        }
        let external = keyword == "EXTERNPROTO";
        let declaration = if external { "EXTERNPROTO" } else { "PROTO" };
        let name = identifier_at(tokens, index + 1, declaration, index)?;
        let interface_start = expect_kind(
            tokens,
            index + 2,
            Vrml97TokenKind::LeftBracket,
            declaration,
            index,
        )?;
        let interface_end = matching_end(tokens, interface_start, false).ok_or(
            Vrml97SourceIdentityError::MalformedDeclaration {
                declaration: if external { "EXTERNPROTO" } else { "PROTO" },
                token_index: index,
            },
        )?;
        let parent = scope_at(index, &ranges);
        if prototypes
            .iter()
            .any(|prototype| prototype.declaration_scope == parent && prototype.name == name)
        {
            return Err(Vrml97SourceIdentityError::DuplicatePrototype {
                scope: parent,
                name: name.to_owned(),
            });
        }
        if external {
            let (external_urls, url_end) = external_urls_at(tokens, interface_end + 1, index)?;
            prototypes.push(Vrml97PrototypeDeclaration {
                id: Vrml97SourcePrototypeId(
                    u32::try_from(prototypes.len())
                        .map_err(|_| Vrml97SourceIdentityError::IdentityOverflow)?,
                ),
                declaration_scope: parent,
                body_scope: None,
                name: name.to_owned(),
                external: true,
                external_urls,
                source_order: index,
                available_after: url_end,
                span: span_through(tokens, index, url_end),
            });
        } else {
            let scope = Vrml97SourceScopeId(next_scope);
            next_scope = next_scope
                .checked_add(1)
                .ok_or(Vrml97SourceIdentityError::IdentityOverflow)?;
            let body_start = expect_kind(
                tokens,
                interface_end + 1,
                Vrml97TokenKind::LeftBrace,
                "PROTO",
                index,
            )?;
            let body_end = matching_end(tokens, body_start, true).ok_or(
                Vrml97SourceIdentityError::MalformedDeclaration {
                    declaration: "PROTO",
                    token_index: index,
                },
            )?;
            ranges.push(ScopeRange {
                id: scope,
                parent,
                start: body_start + 1,
                end: body_end,
            });
            prototypes.push(Vrml97PrototypeDeclaration {
                id: Vrml97SourcePrototypeId(
                    u32::try_from(prototypes.len())
                        .map_err(|_| Vrml97SourceIdentityError::IdentityOverflow)?,
                ),
                declaration_scope: parent,
                body_scope: Some(scope),
                name: name.to_owned(),
                external: false,
                external_urls: Vec::new(),
                source_order: index,
                available_after: body_end,
                span: span_through(tokens, index, body_end),
            });
        }
    }
    Ok((ranges, prototypes))
}

fn external_urls_at(
    tokens: &[Vrml97Token],
    start: usize,
    declaration_index: usize,
) -> Result<(Vec<String>, usize), Vrml97SourceIdentityError> {
    match tokens.get(start).map(|token| &token.kind) {
        Some(Vrml97TokenKind::String(value)) => Ok((vec![value.clone()], start)),
        Some(Vrml97TokenKind::LeftBracket) => {
            let end = matching_end(tokens, start, false).ok_or(
                Vrml97SourceIdentityError::MalformedDeclaration {
                    declaration: "EXTERNPROTO",
                    token_index: declaration_index,
                },
            )?;
            let mut urls = Vec::new();
            for token in &tokens[start + 1..end] {
                match &token.kind {
                    Vrml97TokenKind::String(value) => urls.push(value.clone()),
                    Vrml97TokenKind::Comma => {}
                    _ => {
                        return Err(Vrml97SourceIdentityError::MalformedDeclaration {
                            declaration: "EXTERNPROTO",
                            token_index: declaration_index,
                        });
                    }
                }
            }
            Ok((urls, end))
        }
        _ => Err(Vrml97SourceIdentityError::MalformedDeclaration {
            declaration: "EXTERNPROTO",
            token_index: declaration_index,
        }),
    }
}

fn assign_token_scopes(token_count: usize, ranges: &[ScopeRange]) -> Vec<Vrml97SourceScopeId> {
    let mut scopes = vec![Vrml97SourceScopeId(0); token_count];
    for range in ranges {
        for scope in &mut scopes[range.start..range.end] {
            *scope = range.id;
        }
    }
    scopes
}

fn scope_at(index: usize, ranges: &[ScopeRange]) -> Vrml97SourceScopeId {
    ranges
        .iter()
        .filter(|range| range.start <= index && index < range.end)
        .map(|range| range.id)
        .next_back()
        .unwrap_or(Vrml97SourceScopeId(0))
}

fn parent_scope(ranges: &[ScopeRange], scope: Vrml97SourceScopeId) -> Option<Vrml97SourceScopeId> {
    ranges
        .iter()
        .find(|range| range.id == scope)
        .map(|range| range.parent)
}

fn resolve_prototype<'a>(
    prototypes: &'a [Vrml97PrototypeDeclaration],
    ranges: &[ScopeRange],
    mut scope: Vrml97SourceScopeId,
    name: &str,
    source_order: usize,
) -> Option<&'a Vrml97PrototypeDeclaration> {
    loop {
        if let Some(prototype) = prototypes.iter().rev().find(|prototype| {
            prototype.declaration_scope == scope
                && prototype.name == name
                && prototype.available_after < source_order
        }) {
            return Some(prototype);
        }
        if scope == Vrml97SourceScopeId(0) {
            return None;
        }
        scope = parent_scope(ranges, scope)?;
    }
}

fn enclosing_prototype_named(
    prototypes: &[Vrml97PrototypeDeclaration],
    ranges: &[ScopeRange],
    mut scope: Vrml97SourceScopeId,
    name: &str,
) -> bool {
    loop {
        if prototypes
            .iter()
            .any(|prototype| prototype.body_scope == Some(scope) && prototype.name == name)
        {
            return true;
        }
        if scope == Vrml97SourceScopeId(0) {
            return false;
        }
        let Some(parent) = parent_scope(ranges, scope) else {
            return false;
        };
        scope = parent;
    }
}

fn resolve_definition(
    definitions: &[Vrml97SourceDefinition],
    scope: Vrml97SourceScopeId,
    name: &str,
    before_source_order: usize,
) -> Option<Vrml97SourceNodeId> {
    definitions
        .iter()
        .rev()
        .find(|definition| {
            definition.scope == scope
                && definition.name == name
                && definition.source_order < before_source_order
        })
        .map(|definition| definition.id)
}

fn resolve_route_endpoint(
    endpoint: &str,
    route_token_index: usize,
    scope: Vrml97SourceScopeId,
    definitions: &[Vrml97SourceDefinition],
) -> Result<Vrml97SourceRouteEndpoint, Vrml97SourceIdentityError> {
    let Some((node_name, event_name)) = endpoint.split_once('.') else {
        return Err(Vrml97SourceIdentityError::MalformedDeclaration {
            declaration: "ROUTE",
            token_index: route_token_index,
        });
    };
    let target =
        resolve_definition(definitions, scope, node_name, route_token_index).ok_or_else(|| {
            Vrml97SourceIdentityError::UnresolvedRouteEndpoint {
                scope,
                endpoint: endpoint.to_owned(),
            }
        })?;
    Ok(Vrml97SourceRouteEndpoint {
        node_name: node_name.to_owned(),
        event_name: event_name.to_owned(),
        target,
    })
}

fn identifier_at<'a>(
    tokens: &'a [Vrml97Token],
    index: usize,
    declaration: &'static str,
    declaration_index: usize,
) -> Result<&'a str, Vrml97SourceIdentityError> {
    tokens
        .get(index)
        .and_then(|token| token.kind.identifier())
        .ok_or(Vrml97SourceIdentityError::MalformedDeclaration {
            declaration,
            token_index: declaration_index,
        })
}

fn expect_kind(
    tokens: &[Vrml97Token],
    index: usize,
    expected: Vrml97TokenKind,
    declaration: &'static str,
    declaration_index: usize,
) -> Result<usize, Vrml97SourceIdentityError> {
    if tokens.get(index).map(|token| &token.kind) == Some(&expected) {
        Ok(index)
    } else {
        Err(Vrml97SourceIdentityError::MalformedDeclaration {
            declaration,
            token_index: declaration_index,
        })
    }
}

fn matching_end(tokens: &[Vrml97Token], start: usize, brace: bool) -> Option<usize> {
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        let opens = matches!(
            (&token.kind, brace),
            (Vrml97TokenKind::LeftBrace, true) | (Vrml97TokenKind::LeftBracket, false)
        );
        let closes = matches!(
            (&token.kind, brace),
            (Vrml97TokenKind::RightBrace, true) | (Vrml97TokenKind::RightBracket, false)
        );
        if opens {
            depth += 1;
        } else if closes {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

fn span_through(tokens: &[Vrml97Token], start: usize, end: usize) -> Vrml97SourceSpan {
    Vrml97SourceSpan {
        start: tokens[start].span.start,
        end: tokens[end].span.end,
    }
}

fn identity_fingerprint(
    source_fingerprint: &str,
    definitions: &[Vrml97SourceDefinition],
    references: &[Vrml97SourceReference],
    routes: &[Vrml97SourceRoute],
    prototypes: &[Vrml97PrototypeDeclaration],
    prototype_instances: &[Vrml97PrototypeInstance],
) -> String {
    let mut hash = blake3::Hasher::new();
    hash.update(source_fingerprint.as_bytes());
    for definition in definitions {
        hash.update(&definition.id.0.to_le_bytes());
        hash.update(&definition.scope.0.to_le_bytes());
        hash.update(definition.name.as_bytes());
        hash.update(&[0]);
        hash.update(definition.node_type.as_bytes());
        hash.update(&definition.source_order.to_le_bytes());
        hash.update(&[0]);
    }
    for reference in references {
        hash.update(&reference.id.0.to_le_bytes());
        hash.update(&reference.scope.0.to_le_bytes());
        hash.update(reference.name.as_bytes());
        hash.update(&reference.target.0.to_le_bytes());
        hash.update(&reference.source_order.to_le_bytes());
    }
    for route in routes {
        hash.update(&route.id.0.to_le_bytes());
        hash.update(&route.scope.0.to_le_bytes());
        hash.update(route.from.node_name.as_bytes());
        hash.update(route.from.event_name.as_bytes());
        hash.update(route.to.node_name.as_bytes());
        hash.update(route.to.event_name.as_bytes());
        hash.update(&route.source_order.to_le_bytes());
    }
    for prototype in prototypes {
        hash.update(&prototype.id.0.to_le_bytes());
        hash.update(&prototype.declaration_scope.0.to_le_bytes());
        hash.update(
            &prototype
                .body_scope
                .map_or(u32::MAX, |scope| scope.0)
                .to_le_bytes(),
        );
        hash.update(prototype.name.as_bytes());
        hash.update(&[u8::from(prototype.external)]);
        for url in &prototype.external_urls {
            hash.update(url.as_bytes());
            hash.update(&[0]);
        }
        hash.update(&prototype.source_order.to_le_bytes());
        hash.update(&prototype.available_after.to_le_bytes());
    }
    for instance in prototype_instances {
        hash.update(&instance.id.0.to_le_bytes());
        hash.update(&instance.scope.0.to_le_bytes());
        hash.update(&instance.prototype.0.to_le_bytes());
        hash.update(instance.name.as_bytes());
        hash.update(&instance.source_order.to_le_bytes());
        hash.update(&[u8::from(instance.expanded)]);
    }
    hash.finalize().to_hex().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    use crate::{decode_vrml97, decode_vrml97_file, Vrml97DecodeLimits};

    fn observe(source: &str) -> Vrml97SourceIdentityObservation {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_source_identities(&document).unwrap()
    }

    #[test]
    fn repeated_uses_keep_occurrence_identity_and_share_one_source_target() {
        let observation = observe(
            "#VRML V2.0 utf8\nDEF SHARED Shape { }\nGroup { children [ USE SHARED USE SHARED ] }\n",
        );
        assert_eq!(observation.definitions.len(), 1);
        assert_eq!(observation.references.len(), 2);
        assert_ne!(observation.references[0].id, observation.references[1].id);
        assert_eq!(
            observation.references[0].target,
            observation.definitions[0].id
        );
        assert_eq!(
            observation.references[1].target,
            observation.definitions[0].id
        );
    }

    #[test]
    fn repeated_definition_name_resolves_to_closest_preceding_definition() {
        let observation = observe(concat!(
            "#VRML V2.0 utf8\n",
            "DEF SAME Shape { } USE SAME\n",
            "DEF SAME Transform { } USE SAME\n",
        ));
        assert_eq!(observation.definitions.len(), 2);
        assert_eq!(observation.references.len(), 2);
        assert_eq!(
            observation.references[0].target,
            observation.definitions[0].id
        );
        assert_eq!(
            observation.references[1].target,
            observation.definitions[1].id
        );
    }

    #[test]
    fn prototype_def_use_scope_does_not_capture_outer_definition() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nDEF OUTER Shape { } PROTO P [ ] { USE OUTER }\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        assert!(matches!(
            observe_vrml97_source_identities(&document),
            Err(Vrml97SourceIdentityError::UnresolvedReference {
                name,
                ..
            }) if name == "OUTER"
        ));
    }

    #[test]
    fn prototype_scopes_isolate_equal_definition_names_and_routes_stay_unexecuted() {
        let observation = observe(concat!(
            "#VRML V2.0 utf8\n",
            "PROTO A [ ] { DEF LOCAL TimeSensor { } ROUTE LOCAL.out TO LOCAL.in }\n",
            "PROTO B [ ] { DEF LOCAL TimeSensor { } USE LOCAL }\n",
        ));
        assert_eq!(observation.prototypes.len(), 2);
        assert_eq!(observation.definitions.len(), 2);
        assert_ne!(
            observation.definitions[0].scope,
            observation.definitions[1].scope
        );
        assert_eq!(
            observation.references[0].target,
            observation.definitions[1].id
        );
        assert_eq!(observation.routes.len(), 1);
        assert!(!observation.routes[0].executed);
    }

    #[test]
    fn interpretation_failure_leaves_decoded_document_available() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nGroup { children [ USE MISSING ] }\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        assert!(matches!(
            observe_vrml97_source_identities(&document),
            Err(Vrml97SourceIdentityError::UnresolvedReference { .. })
        ));
        assert!(!document.tokens.is_empty());
    }

    #[test]
    fn identity_fingerprint_is_stable_for_equal_source() {
        let first = observe("#VRML V2.0 utf8\nDEF A Shape { } USE A\n");
        let second = observe("#VRML V2.0 utf8\nDEF A Shape { } USE A\n");
        assert_eq!(first.fingerprint, second.fingerprint);
    }

    #[test]
    fn unresolved_route_endpoint_is_attributed_without_executing_routes() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nDEF A TimeSensor { } ROUTE A.out TO MISSING.in\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        assert!(matches!(
            observe_vrml97_source_identities(&document),
            Err(Vrml97SourceIdentityError::UnresolvedRouteEndpoint {
                endpoint,
                ..
            }) if endpoint == "MISSING.in"
        ));
    }

    #[test]
    fn malformed_route_reports_the_route_token_index() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nDEF A TimeSensor { } ROUTE A TO A.in\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        assert!(matches!(
            observe_vrml97_source_identities(&document),
            Err(Vrml97SourceIdentityError::MalformedDeclaration {
                declaration: "ROUTE",
                token_index: 5,
            })
        ));
    }

    #[test]
    fn external_prototype_retains_declaration_without_inventing_a_body_scope() {
        let observation = observe(concat!(
            "#VRML V2.0 utf8\n",
            "EXTERNPROTO Remote [ ] [ \"remote.wrl#Remote\" ]\n",
        ));
        assert_eq!(observation.report.scopes, 1);
        assert_eq!(observation.report.external_prototypes, 1);
        assert_eq!(observation.prototypes[0].body_scope, None);
        assert!(observation.prototypes[0].external);
        assert_eq!(
            observation.prototypes[0].external_urls,
            ["remote.wrl#Remote"]
        );
    }

    #[test]
    fn external_prototype_retains_single_unbracketed_url_without_resolution() {
        let observation = observe(concat!(
            "#VRML V2.0 utf8\n",
            "EXTERNPROTO Remote [ ] \"remote.wrl#Remote\"\n",
        ));
        assert_eq!(
            observation.prototypes[0].external_urls,
            ["remote.wrl#Remote"]
        );
    }

    #[test]
    fn prototype_instance_retains_source_link_without_expansion() {
        let observation = observe(concat!(
            "#VRML V2.0 utf8\n",
            "PROTO Custom [ ] { Shape { } }\n",
            "DEF INSTANCE Custom { }\n",
        ));
        assert_eq!(observation.prototype_instances.len(), 1);
        assert_eq!(
            observation.prototype_instances[0].prototype,
            observation.prototypes[0].id
        );
        assert!(!observation.prototype_instances[0].expanded);
    }

    #[test]
    fn recursive_prototype_instance_rejects_before_expansion() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nPROTO Recursive [ ] { Recursive { } }\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        assert!(matches!(
            observe_vrml97_source_identities(&document),
            Err(Vrml97SourceIdentityError::RecursivePrototype {
                name,
                ..
            }) if name == "Recursive"
        ));
    }

    #[test]
    fn duplicate_prototype_name_in_one_scope_rejects() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nPROTO Same [ ] { Shape { } } PROTO Same [ ] { Group { } }\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        assert!(matches!(
            observe_vrml97_source_identities(&document),
            Err(Vrml97SourceIdentityError::DuplicatePrototype {
                name,
                ..
            }) if name == "Same"
        ));
    }

    #[test]
    fn selected_corpus_supports_identity_observation() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d");
        let mut paths = Vec::new();
        collect_vrml_files(&root, &mut paths);
        paths.sort();
        assert_eq!(paths.len(), 13);
        for path in paths {
            let document = decode_vrml97_file(&path, Vrml97DecodeLimits::default()).unwrap();
            observe_vrml97_source_identities(&document)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }

    #[test]
    fn selected_declaration_witnesses_retain_their_specific_source_semantics() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d");

        let external = observe_file(&root.join("Miscellaneous/EXTERNPROTO/different_name.wrl"));
        assert_eq!(external.report.external_prototypes, 1);
        assert_eq!(external.report.prototype_instances, 1);
        assert_eq!(external.prototypes[0].external_urls.len(), 4);
        assert!(!external.prototype_instances[0].expanded);

        let internal = observe_file(&root.join("Miscellaneous/PROTO/route_inside.wrl"));
        assert_eq!(internal.report.prototypes, 1);
        assert_eq!(internal.report.prototype_instances, 1);
        assert_eq!(internal.report.routes, 1);
        assert!(internal.routes.iter().all(|route| !route.executed));

        let routed = observe_file(&root.join("Interpolators/PositionInterpolator/simple.wrl"));
        assert_eq!(routed.report.routes, 2);
        assert!(routed.routes.iter().all(|route| !route.executed));
    }

    fn observe_file(path: &Path) -> Vrml97SourceIdentityObservation {
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_source_identities(&document).unwrap()
    }

    fn collect_vrml_files(root: &Path, paths: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(root).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                collect_vrml_files(&path, paths);
            } else if path.extension().and_then(|extension| extension.to_str()) == Some("wrl") {
                paths.push(path);
            }
        }
    }
}
