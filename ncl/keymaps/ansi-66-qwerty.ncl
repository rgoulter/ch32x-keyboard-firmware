let K = import "keys.ncl" in

{
  # Conventional ANSI typing, with six separate thumb keys.
  keys = [
    K.GRV,   K.N1,    K.N2,    K.N3,    K.N4,    K.N5,    K.N6,    K.N7,    K.N8,    K.N9,    K.N0,    K.MINS,  K.EQLS,  K.BSPC,
      K.TAB,   K.Q,     K.W,     K.E,     K.R,     K.T,     K.Y,     K.U,     K.I,     K.O,     K.P,     K.LBRK,  K.RBRK,  K.BSLS,
        K.CAPS,  K.A,     K.S,     K.D,     K.F,     K.G,     K.H,     K.J,     K.K,     K.L,     K.SCLN,  K.QUOT,  K.RET,
          K.LSFT,  K.Z,     K.X,     K.C,     K.V,     K.B,     K.N,     K.M,     K.COMM,  K.DOT,   K.SLSH,  K.RSFT,
    K.LCTL,  K.LGUI,  K.LALT,  K.TAB,   K.ESC,   K.SPC,   K.BSPC,  K.RET,   K.DEL,   K.RALT,  K.RGUI,  K.APPN,  K.RCTL,
  ],
}
