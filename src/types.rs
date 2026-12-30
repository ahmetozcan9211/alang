//! Tip ortamı (struct/enum şablonları), yerine koyma ve birleştirme (unification).

use crate::ast::*;
use std::collections::HashMap;

#[derive(Default)]
pub struct TypeEnv {
    pub structs: HashMap<String, StructDef>,
    pub enums: HashMap<String, EnumDef>,
}

pub fn param_map(tparams: &[String], args: &[Type]) -> HashMap<String, Type> {
    tparams.iter().cloned().zip(args.iter().cloned()).collect()
}

/// Tip parametrelerini somut tiplerle değiştirir.
pub fn subst(t: &Type, map: &HashMap<String, Type>) -> Type {
    match t {
        Type::Param(p) => map.get(p).cloned().unwrap_or_else(|| t.clone()),
        Type::Array(e) => Type::Array(Box::new(subst(e, map))),
        Type::Named(n, args) => Type::Named(n.clone(), args.iter().map(|a| subst(a, map)).collect()),
        Type::Fn(ps, r) => Type::Fn(ps.iter().map(|p| subst(p, map)).collect(), Box::new(subst(r, map))),
        _ => t.clone(),
    }
}

/// Soyut denetimde kullanılan katı (rigid) tip parametresi mi? (`T'`)
pub fn is_rigid(p: &str) -> bool {
    p.ends_with('\'')
}

pub fn is_concrete(t: &Type) -> bool {
    match t {
        Type::Param(p) => is_rigid(p),
        Type::Unknown => false,
        Type::Array(e) => is_concrete(e),
        Type::Named(_, a) => a.iter().all(is_concrete),
        Type::Fn(ps, r) => ps.iter().all(is_concrete) && is_concrete(r),
        _ => true,
    }
}

/// `pat` içindeki tip parametrelerini `actual` ile eşleştirir.
pub fn unify(pat: &Type, actual: &Type, map: &mut HashMap<String, Type>) -> bool {
    match (pat, actual) {
        (Type::Param(p), _) if !is_rigid(p) => match map.get(p) {
            Some(b) => b == actual,
            None => {
                map.insert(p.clone(), actual.clone());
                true
            }
        },
        (Type::Array(a), Type::Array(b)) => unify(a, b, map),
        (Type::Named(n1, a1), Type::Named(n2, a2)) => {
            n1 == n2 && a1.len() == a2.len() && a1.iter().zip(a2).all(|(x, y)| unify(x, y, map))
        }
        (Type::Fn(p1, r1), Type::Fn(p2, r2)) => {
            p1.len() == p2.len() && p1.iter().zip(p2).all(|(x, y)| unify(x, y, map)) && unify(r1, r2, map)
        }
        _ => pat == actual,
    }
}

impl TypeEnv {
    /// Somut bir struct tipinin alanları (tip argümanları yerine konmuş).
    pub fn struct_fields(&self, t: &Type) -> Option<Vec<(String, Type)>> {
        let Type::Named(n, args) = t else { return None };
        let s = self.structs.get(n)?;
        let map = param_map(&s.tparams, args);
        Some(s.fields.iter().map(|f| (f.name.clone(), subst(&f.ty, &map))).collect())
    }

    /// Somut bir enum tipinin varyantları (tip argümanları yerine konmuş).
    pub fn enum_variants(&self, t: &Type) -> Option<Vec<(String, Vec<Type>)>> {
        let Type::Named(n, args) = t else { return None };
        let e = self.enums.get(n)?;
        let map = param_map(&e.tparams, args);
        Some(e.variants.iter().map(|v| (v.name.clone(), v.fields.iter().map(|f| subst(f, &map)).collect())).collect())
    }

    pub fn variant_index(&self, enum_name: &str, variant: &str) -> usize {
        self.enums[enum_name].variants.iter().position(|v| v.name == variant).expect("varyant bulunamadı")
    }
}
