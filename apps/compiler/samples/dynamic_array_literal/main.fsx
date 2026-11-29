let rec method0 (v0 : (int32 []), v1 : int32) : int32 =
    let v2 : int32 = v0.Length
    let v3 : int32 = v1 + v2
    let v4 : int32 = v3 - 11757
    v4
let xs_v0 : (int32 []) = [|3; 5; 7; 11|]
let i_v1 : int32 = 3
let v2 : int32 = xs_v0.[int 0]
let v3 : int32 = xs_v0.[int 1]
let v4 : int32 = 10 * v3
let v5 : int32 = v2 + v4
let v6 : int32 = xs_v0.[int 2]
let v7 : int32 = 100 * v6
let v8 : int32 = v5 + v7
let v9 : int32 = xs_v0.[int i_v1]
let v10 : int32 = 1000 * v9
let weighted_v11 : int32 = v8 + v10
method0(xs_v0, weighted_v11)
