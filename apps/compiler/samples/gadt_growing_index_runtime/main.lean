set_option linter.all false
set_option maxHeartbeats 0
class SpiralToInt (α : Type) where toI : α → Int
instance : SpiralToInt Int8 := ⟨Int8.toInt⟩
instance : SpiralToInt Int16 := ⟨Int16.toInt⟩
instance : SpiralToInt Int32 := ⟨Int32.toInt⟩
instance : SpiralToInt Int64 := ⟨Int64.toInt⟩
instance : SpiralToInt UInt8 := ⟨fun x => x.toNat⟩
instance : SpiralToInt UInt16 := ⟨fun x => x.toNat⟩
instance : SpiralToInt UInt32 := ⟨fun x => x.toNat⟩
instance : SpiralToInt UInt64 := ⟨fun x => x.toNat⟩
instance : SpiralToInt Float := ⟨fun x => if x < 0 then -(Int.ofNat (Float.toUInt64 (-x)).toNat) else Int.ofNat (Float.toUInt64 x).toNat⟩
instance : SpiralToInt Float32 := ⟨fun x => if x < 0 then -(Int.ofNat (Float32.toUInt64 (-x)).toNat) else Int.ofNat (Float32.toUInt64 x).toNat⟩
def spiralFail {α : Type} (msg : String) : IO α := throw (IO.userError msg)
def spiralIdx {α : Type} [SpiralToInt α] (i : α) : Nat := (SpiralToInt.toI i).toNat
def spiralAbort {α : Type} [Inhabited α] : IO α := do (← IO.getStdout).flush; IO.Process.exit 3
def spiralIsContinuation (b : UInt8) : Bool := b &&& 0xC0 == 0x80
def spiralIndex {α : Type} (xs : Array α) (i : Nat) : IO α := match xs[i]? with
  | some x => pure x
  | none => IO.Process.exit 3
def spiralStringSlice (s : String) (a b : Int) : IO String := do
  let bytes := s.toUTF8
  let length : Int := bytes.size
  if a < 0 || a > length || b < a - 1 || b >= length then spiralAbort
  else if b >= a && (spiralIsContinuation (bytes.get! a.toNat) || (b + 1 < length && spiralIsContinuation (bytes.get! (b + 1).toNat))) then spiralAbort
  else pure (String.Pos.Raw.extract s ⟨a.toNat⟩ ⟨(b + 1).toNat⟩)
mutual
inductive U0 where
  | VZ : U0
  | VS : U0 → U0
end
deriving instance Inhabited for U0
mutual
inductive U1 where
  | Var : U0 → U1
  | Lam : U1 → U1
  | App : U1 → U1 → U1
end
deriving instance Inhabited for U1
def U0.spiralTag : U0 → Int32
  | .VZ .. => 0
  | .VS .. => 1
def U1.spiralTag : U1 → Int32
  | .Var .. => 0
  | .Lam .. => 1
  | .App .. => 2
mutual
partial def size_3 (p0 : U1) : IO Int32 := do
    let mut v0 : U1 := p0
    let mut v5 : U1 := default
    let mut v6 : U1 := default
    let mut v7 : Int32 := default
    let mut v8 : Int32 := default
    let mut v9 : Int32 := default
    let mut v10 : Int32 := default
    let mut v2 : U1 := default
    let mut v3 : Int32 := default
    let mut v4 : Int32 := default
    let mut v1 : U0 := default
    match v0 with
    | U1.App f5 f6 =>
        v5 := f5
        v6 := f6
        v7 := (← size_3 v5)
        v8 := ((1 : Int32) + v7)
        v9 := (← size_3 v6)
        v10 := (v8 + v9)
        return v10
    | U1.Lam f2 =>
        v2 := f2
        v3 := (← size_2 v2)
        v4 := ((1 : Int32) + v3)
        return v4
    | U1.Var f1 =>
        v1 := f1
        return (1 : Int32)
partial def size_2 (p0 : U1) : IO Int32 := do
    let mut v0 : U1 := p0
    let mut v5 : U1 := default
    let mut v6 : U1 := default
    let mut v7 : Int32 := default
    let mut v8 : Int32 := default
    let mut v9 : Int32 := default
    let mut v10 : Int32 := default
    let mut v2 : U1 := default
    let mut v3 : Int32 := default
    let mut v4 : Int32 := default
    let mut v1 : U0 := default
    match v0 with
    | U1.App f5 f6 =>
        v5 := f5
        v6 := f6
        v7 := (← size_3 v5)
        v8 := ((1 : Int32) + v7)
        v9 := (← size_3 v6)
        v10 := (v8 + v9)
        return v10
    | U1.Lam f2 =>
        v2 := f2
        v3 := (← size_2 v2)
        v4 := ((1 : Int32) + v3)
        return v4
    | U1.Var f1 =>
        v1 := f1
        return (1 : Int32)
partial def size_1 (p0 : U1) : IO Int32 := do
    let mut v0 : U1 := p0
    let mut v5 : U1 := default
    let mut v6 : U1 := default
    let mut v7 : Int32 := default
    let mut v8 : Int32 := default
    let mut v9 : Int32 := default
    let mut v10 : Int32 := default
    let mut v2 : U1 := default
    let mut v3 : Int32 := default
    let mut v4 : Int32 := default
    let mut v1 : U0 := default
    match v0 with
    | U1.App f5 f6 =>
        v5 := f5
        v6 := f6
        v7 := (← size_1 v5)
        v8 := ((1 : Int32) + v7)
        v9 := (← size_1 v6)
        v10 := (v8 + v9)
        return v10
    | U1.Lam f2 =>
        v2 := f2
        v3 := (← size_2 v2)
        v4 := ((1 : Int32) + v3)
        return v4
    | U1.Var f1 =>
        v1 := f1
        return (1 : Int32)
partial def size_0 (p0 : U1) : IO Int32 := do
    let mut v0 : U1 := p0
    let mut v5 : U1 := default
    let mut v6 : U1 := default
    let mut v7 : Int32 := default
    let mut v8 : Int32 := default
    let mut v9 : Int32 := default
    let mut v10 : Int32 := default
    let mut v2 : U1 := default
    let mut v3 : Int32 := default
    let mut v4 : Int32 := default
    let mut v1 : U0 := default
    match v0 with
    | U1.App f5 f6 =>
        v5 := f5
        v6 := f6
        v7 := (← size_1 v5)
        v8 := ((1 : Int32) + v7)
        v9 := (← size_1 v6)
        v10 := (v8 + v9)
        return v10
    | U1.Lam f2 =>
        v2 := f2
        v3 := (← size_2 v2)
        v4 := ((1 : Int32) + v3)
        return v4
    | U1.Var f1 =>
        v1 := f1
        return (1 : Int32)
partial def spiralMain : IO Int32 := do
    let v0 : U0 := U0.VZ
    let v1 : U1 := (U1.Var v0)
    let v2 : U0 := U0.VZ
    let v3 : U0 := (U0.VS v2)
    let v4 : U1 := (U1.Var v3)
    let v5 : U1 := (U1.Lam v4)
    let v6 : U1 := (U1.App v1 v5)
    let v7 : U1 := (U1.Lam v6)
    return (← size_0 v7)
end
def main : IO UInt32 := do
  let code ← spiralMain
  return code.toUInt32
