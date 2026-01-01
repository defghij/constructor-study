//! This module creates a type dependence graph that looks like the following: 
//! ```text
//!           <Root>
//!           /    \
//!          B      C
//!         /      / \
//!        L      D   E*
//!                  / \
//!                 V'  V''
//!               /      \
//!              F        G
//!             /          \
//!            L            L
//!```
//! 
//! Here <Root> is the top level type [Root] which we would like to parametrically construct at the
//! highest level.
//!
//! `L` is a leaf node of the tree. This means that the types instantiation does not depend on
//! another type.
//!
//! The remaining nodes are intermediary types that depend on the existence of another type.
//! Specifically, that other type must have some form of constructor-- whatever that may be. 
//!
//! There is a decision point in this tree denoted with an asterisk (E*). The children of this node
//! are variants with their own inner data type. We need some way to indicate which variant we want
//! to construct for this type. 
//!
//! As one might expect, this decision point must be resolvable at the Root. If leveraging the type
//! system then it must be known at compile time.

#[derive(PartialEq, Debug)]
pub struct Root {
    pub b: NodeB,
    pub c: NodeC
} 

#[derive(PartialEq, Debug)]
pub struct NodeB { pub data: Leaf }

#[derive(PartialEq, Debug)]
pub struct NodeC {
    pub d: NodeD,
    pub e: NodeE,
}

#[derive(PartialEq, Debug)]
pub struct NodeD {}

#[derive(PartialEq, Debug)]
pub enum NodeE {
    VariantA(NodeF),
    VariantB(NodeG)
}

#[derive(PartialEq, Debug)]
pub struct NodeF { pub data: Leaf, }

#[derive(PartialEq, Debug)]
pub struct NodeG { pub data: Leaf }

#[derive(PartialEq, Debug)]
pub struct Leaf { pub data: u64 }
