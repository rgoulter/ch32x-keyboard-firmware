let K = import "keys.ncl" in
let FN = K.layer_mod.hold 1 in

{
  layers = [
    [
      K.TAB,   K.Q,     K.W,     K.E,     K.R,     K.T,     K.Y,     K.U,     K.I,     K.O,     K.P,     K.BSPC,
      K.ESC,   K.A,     K.S,     K.D,     K.F,     K.G,     K.H,     K.J,     K.K,     K.L,     K.SCLN,  K.QUOT,
      K.LSFT,  K.Z,     K.X,     K.C,     K.V,     K.B,     K.N,     K.M,     K.COMM,  K.DOT,   K.SLSH,  K.RSFT,
      K.LCTL,  K.LGUI,  K.LALT,  FN,      K.SPC,   K.SPC,   K.RET,   K.DEL,   K.LEFT,  K.DOWN,  K.UP,    K.RGHT,
    ],
    # Hold Fn for numbers, punctuation and function keys. Fn+Esc enters ROM ISP.
    [
      K.GRV,   K.N1,    K.N2,    K.N3,    K.N4,    K.N5,    K.N6,    K.N7,    K.N8,    K.N9,    K.N0,    K.DEL,
      K.BOOT,  K.F1,    K.F2,    K.F3,    K.F4,    K.F5,    K.F6,    K.F7,    K.F8,    K.F9,    K.F10,   K.F11,
      K.TTTT,  K.F12,   K.MINS,  K.EQLS,  K.LBRK,  K.RBRK,  K.BSLS,  K.TTTT,  K.HOME,  K.PGDN,  K.PGUP,  K.END,
      K.TTTT,  K.TTTT,  K.TTTT,  K.XXXX,  K.TTTT,  K.TTTT,  K.TTTT,  K.TTTT,  K.TTTT,  K.TTTT,  K.TTTT,  K.TTTT,
    ],
  ],
}
