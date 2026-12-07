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
inductive U1 where
  | Eps : U1
  | NotNo : U0 → U1
inductive U0 where
  | Never : U0
  | NotYes : U1 → U0
end
deriving instance Inhabited for U1
deriving instance Inhabited for U0
def U1.spiralTag : U1 → Int32
  | .Eps .. => 0
  | .NotNo .. => 1
def U0.spiralTag : U0 → Int32
  | .Never .. => 2
  | .NotYes .. => 3
mutual
partial def no_depth_1 (p0 : U0) : IO Int32 := do
    let mut v0 : U0 := p0
    let mut v1 : U1 := default
    let mut v2 : Int32 := default
    let mut v3 : Int32 := default
    match v0 with
    | U0.Never =>
        return (2 : Int32)
    | U0.NotYes f1 =>
        v1 := f1
        v2 := (← yes_depth_0 v1)
        v3 := ((1 : Int32) + v2)
        return v3
partial def yes_depth_0 (p0 : U1) : IO Int32 := do
    let mut v0 : U1 := p0
    let mut v1 : U0 := default
    let mut v2 : Int32 := default
    let mut v3 : Int32 := default
    match v0 with
    | U1.Eps =>
        return (1 : Int32)
    | U1.NotNo f1 =>
        v1 := f1
        v2 := (← no_depth_1 v1)
        v3 := ((1 : Int32) + v2)
        return v3
partial def spiralMain : IO Int32 := do
    let v0 : U0 := U0.Never
    let v1 : U1 := (U1.NotNo v0)
    let v2 : U0 := (U0.NotYes v1)
    let v3 : U1 := (U1.NotNo v2)
    return (← yes_depth_0 v3)
end
def main : IO UInt32 := do
  let code ← spiralMain
  return code.toUInt32
