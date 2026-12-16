/* FishMaxSize(int) */

undefined8 FishMaxSize(int param_1)

{
  undefined8 uVar1;

  uVar1 = 200;
  if (param_1 < 0xdd8) {
    if (0xc99 < param_1) {
      if (param_1 < 0xd6e) {
        if (param_1 == 0xc9a) {
          return 0xb4;
        }
        if (param_1 != 0xd6a) {
          if (param_1 != 0xd6c) {
            return 200;
          }
          return 0x96;
        }
        return 0x96;
      }
      switch(param_1) {
      case 0xd7a:
                    /* catch() { ... } // from try @ 00b32f94 with catch @ 00b332b4 */
        return 0x96;
      case 0xd7b:
      case 0xd7d:
      case 0xd7e:
      case 0xd7f:
      case 0xd81:
        return 200;
      case 0xd7c:
      case 0xd80:
        return 100;
      case 0xd82:
        goto switchD_00b33138_caseD_bd6;
      default:
        if (param_1 == 0xd6e) {
          return 0x96;
        }
        if (param_1 != 0xd70) {
          return 200;
        }
        return 0x96;
      }
    }
    if (0xc95 < param_1) {
      if (param_1 == 0xc96) {
        return 0x78;
      }
      if (param_1 != 0xc98) {
        return 200;
      }
      return 0x96;
    }
    switch(param_1) {
    case 0xbd2:
      return 0x1e;
    case 0xbd3:
    case 0xbd4:
    case 0xbd5:
    case 0xbd7:
    case 0xbd9:
    case 0xbdb:
    case 0xbdd:
      break;
    case 0xbd6:
      goto switchD_00b33138_caseD_bd6;
    case 0xbd8:
      return 0x5a;
    case 0xbda:
      return 0x78;
    case 0xbdc:
      return 0xa0;
    case 0xbde:
      return 0x46;
    default:
                    /* catch() { ... } // from try @ 00b32fa8 with catch @ 00b332bc */
      if (param_1 == 3000) {
        return 0xf;
      }
    }
  }
  else {
    if (param_1 < 0x154a) {
      if (param_1 < 0xea2) {
        if (param_1 == 0xdd8) {
          return 0x96;
        }
        if (param_1 != 0xdde) {
          if (param_1 != 0xe24) {
            return 200;
          }
          return 0x96;
        }
        return 0x96;
      }
      if (param_1 < 0xeec) {
        if (param_1 == 0xea2) {
          return 0x96;
        }
        if (param_1 != 0xee6) {
          return 200;
        }
        return 0xa0;
      }
      if (param_1 == 0xeec) {
        return 0x96;
      }
                    /* catch() { ... } // from try @ 00b3306c with catch @ 00b33274 */
      if (param_1 != 0x13ec) {
        return 200;
      }
      return 0x96;
    }
    if (0x15ab < param_1) {
      if (0x15c5 < param_1) {
                    /* catch() { ... } // from try @ 00b33098 with catch @ 00b3327c */
        if ((param_1 != 0x15c6) && (param_1 != 0x15cc)) {
          return 200;
        }
        return 0xbe;
      }
      if (param_1 == 0x15ac) {
        return 0x3c;
      }
      if (param_1 != 0x15b0) {
        return 200;
      }
      return 0x78;
    }
    if (param_1 != 0x154a) {
      if (param_1 == 0x15a2) {
        return 0xa0;
      }
      if (param_1 != 0x15a6) {
        return 200;
      }
      return 0x3c;
    }
switchD_00b33138_caseD_bd6:
    uVar1 = 0x32;
  }
  return uVar1;
}
