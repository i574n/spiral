local function spiral_wrap_signed(value, bits)
    local modulus = 2 ^ bits
    value = value % modulus
    if value >= modulus / 2 then value = value - modulus end
    return value
end
local function spiral_mul_mod32(a, b)
    a = a % 4294967296
    b = b % 4294967296
    local a_low = a % 65536
    local a_high = (a - a_low) / 65536
    return (a_low * b + ((a_high * b) % 65536) * 65536) % 4294967296
end
local method0
function method0(v0, v1)
    local v2 = #(v0)
    local v3 = spiral_wrap_signed((v1 + v2), 32)
    local v4 = spiral_wrap_signed((v3 - 11757), 32)
    return v4
end

local xs_v0 = { 3, 5, 7, 11 }
local i_v1 = 3
local v2 = (xs_v0)[(0)+1]
local v3 = (xs_v0)[(1)+1]
local v4 = spiral_wrap_signed(spiral_mul_mod32(10, v3), 32)
local v5 = spiral_wrap_signed((v2 + v4), 32)
local v6 = (xs_v0)[(2)+1]
local v7 = spiral_wrap_signed(spiral_mul_mod32(100, v6), 32)
local v8 = spiral_wrap_signed((v5 + v7), 32)
local v9 = (xs_v0)[(i_v1)+1]
local v10 = spiral_wrap_signed(spiral_mul_mod32(1000, v9), 32)
local weighted_v11 = spiral_wrap_signed((v8 + v10), 32)
return method0(xs_v0, weighted_v11)
