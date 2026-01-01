//! In this module we define a parameterized trait and implement it in such a way that we may call
//! the constructor at the root type with some descendant type (decision point) and have the
//! Construction of the root cascade and resolve. 
//!
//! Recall that the type graph is:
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
//! There are two downsides of this approach. This first is that each decision point must be know.
//! Thus, the more decision points the more implementations and types you must maintain. The former
//! in the types above the decision points. The latter in the trait signatures. For the former this
//! can be seen in the below implementation wherein there are two implementation for each type
//! higher in the tree than `E*`-- our decision point. We could have not implemented on of the
//! paths which would simplify things. 
//!
//! The second disadvantage is related to the latter point above. If there is any ambiguity in the 
//! type graph, we must use some additional syntax. If the type tree is unambiguous then we get away
//! with a pleasing top level constructor. 
//!
//! The reason for the additional syntax is that we require some way to use the type system as a
//! selector for which implementation to call if there are more than one. Consider the following:
//! 
//! ```compile_fail
//! trait Lambda<T> { fn func() -> Zeta; }
//! struct Zeta {};
//! impl Lambda<usize> for Zeta { fn func() -> Zeta { Self {}}}
//! impl Lambda<isize> for Zeta { fn func() -> Zeta { Self {}}}
//!
//! fn construct() -> Zeta {
//!     let zeta: Zeta = Zeta::func(); // Cant determine trait implementation
//!     zeta
//! }
//! ```
//! 
//! The reason the above fails is the compiler doesnt know which implementation to choose! We can
//! help it along with some additional syntax:
//!
//! ```
//! # trait Lambda<T> { fn func() -> Zeta; }
//! # struct Zeta {};
//! # impl Lambda<usize> for Zeta { fn func() -> Zeta { Self {}}}
//! # impl Lambda<isize> for Zeta { fn func() -> Zeta { Self {}}}
//!
//! fn construct() -> Zeta {
//!     let zeta: Zeta = <Zeta as Lambda<usize>>::func();
//!     zeta
//! }
//! ```

use crate::graph::*;

/// Construct the top level type [Root] using both paths-- [NodeE::VariantA] and
/// [NodeE::VariantB]-- using both the trait [Constructor] and the expanded literal constructor
/// syntax.
///
/// Notice that the type "hint" in the constructor is actually a type from three levels down-- the
/// inner type of the enum [NodeE]. We kind of "reach down" into the type graph to select which
/// variant we want by using the type of its associated data. 
///
/// Note! This _will not_ work if the associated data in [NodeE] share a Type. Instead, you'd have
/// to use some other type. This _could_ be a zero-sized "marker" type. 
#[test]
fn constructors() {
    type PathA = NodeF; // type alias to make it more pleasing to read
    type PathB = NodeG;

    let path_a_constructed = <Root as Constructor<PathA>>::construct();
    let path_a_expected = Root {
        b: NodeB { 
            data: Leaf { 
                data: u64::default() 
            } 
        },
        c: NodeC{ 
            d: NodeD {},
            e: NodeE::VariantA(NodeF{  // Decision Point!
                data: Leaf { 
                    data: u64::default() 
                } 
            })
        },
    };
    
    assert_eq!(path_a_constructed, path_a_expected);

    let path_b_constructed = <Root as Constructor<PathB>>::construct();
    let path_b_expected = Root {
        b: NodeB { 
            data: Leaf { 
                data: u64::default() 
            } 
        },
        c: NodeC{ 
            d: NodeD {},
            e: NodeE::VariantB(NodeG{   // Decision Point!
                data: Leaf { 
                    data: u64::default() 
                } 
            })
        },
    };

    assert_eq!(path_b_constructed, path_b_expected);
}

#[allow(unused)]
trait Constructor<T> {
    type Output;
    fn construct() -> Self::Output;
}

impl Constructor<u64> for Leaf {
    type Output = Self;

    fn construct() -> Self::Output {
        Self { data: u64::default() }
    }
}

impl Constructor<Self> for NodeG {
    type Output = Self;

    fn construct() -> Self::Output {
        Self { data: Leaf::construct() }
    }
}

impl Constructor<Self> for NodeF {
    type Output = Self;

    fn construct() -> Self::Output {
        Self { data: Leaf::construct() }
    }
}

impl Constructor<NodeF> for NodeE {
    type Output = Self;

    fn construct() -> Self::Output {
        Self::VariantA(<NodeF as Constructor<NodeF>>::construct())
    }
}

impl Constructor<NodeG> for NodeE {
    type Output = Self;

    fn construct() -> Self::Output {
        Self::VariantB(<NodeG as Constructor<NodeG>>::construct())
    }
}

impl Constructor<Self> for NodeD {
    type Output = Self;

    fn construct() -> Self::Output {
        Self { } 
    }
}

impl Constructor<NodeF> for NodeC {
    type Output = Self;

    fn construct() -> Self::Output {
        Self {
            d: NodeD::construct(),
            e: <NodeE as Constructor<NodeF>>::construct(),
        }
    }
}

impl Constructor<NodeG> for NodeC {
    type Output = Self;

    fn construct() -> Self::Output {
        Self {
            d: NodeD::construct(),
            e: <NodeE as Constructor<NodeG>>::construct(),
        }
    }
}

impl Constructor<Self> for NodeB {
    type Output = Self;

    fn construct() -> Self::Output {
        NodeB { data: Leaf::construct() }
    }
}

impl Constructor<NodeG> for Root {
    type Output = Self;

    fn construct() -> Self::Output {
        Root {
            b: NodeB::construct(),
            c: <NodeC as Constructor<NodeG>>::construct(),
        }
    }
}

impl Constructor<NodeF> for Root {
    type Output = Self;

    fn construct() -> Self::Output {
        Root {
            b: NodeB::construct(),
            c: <NodeC as Constructor<NodeF>>::construct(),
        }
    }
}
