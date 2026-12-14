
bool FUN_1402459fc(longlong param_1,longlong param_2)

{
  char cVar1;
  float fVar2;

  cVar1 = FUN_14008e470(param_2,&DAT_140360664);
  if ((cVar1 == '\0') && (cVar1 = FUN_14008e470(param_2,&DAT_14036068c), cVar1 == '\0')) {
    cVar1 = FUN_14008e470(param_2,&DAT_140360724);
    if (cVar1 == '\0') {
      cVar1 = FUN_14008e470(param_2,&DAT_140360734);
      if ((cVar1 == '\0') && (cVar1 = FUN_14008e470(param_2,&DAT_14036075c), cVar1 == '\0')) {
        cVar1 = FUN_14008e470(param_2,&DAT_14036076c);
        if (cVar1 != '\0') {
          *(undefined4 *)(param_1 + 0x1b4) = 5;
          *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
          DAT_14040b7ac = DAT_14040b7ac + 0x46;
          return *(longlong *)(param_2 + 0x10) == 3;
        }
        cVar1 = FUN_14008e470(param_2,&DAT_1403607c4);
        if (cVar1 != '\0') {
          *(undefined4 *)(param_1 + 0x1b4) = 8;
LAB_140245d0a:
          *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
          return *(longlong *)(param_2 + 0x10) == 2;
        }
        cVar1 = FUN_14008e470(param_2,&DAT_1403607fc);
        if ((cVar1 != '\0') || (cVar1 = FUN_14008e470(param_2,&DAT_140360824), cVar1 != '\0')) {
          *(undefined4 *)(param_1 + 0x1b4) = 8;
          *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
          if (*(longlong *)(param_2 + 0x10) == 3) {
            DAT_14040b7b0 = DAT_14040b7b0 + 126607.0;
            return true;
          }
          return false;
        }
        cVar1 = FUN_14008e470(param_2,&DAT_14036083c);
        if (cVar1 != '\0') {
          *(undefined4 *)(param_1 + 0x1b4) = 0xe;
          goto LAB_140245d0a;
        }
        cVar1 = FUN_14008e470(param_2,&DAT_140360864);
        if (cVar1 != '\0') {
          *(undefined4 *)(param_1 + 0x1b4) = 2;
          goto LAB_140245d0a;
        }
        cVar1 = FUN_14008e470(param_2,&DAT_140360878);
        if ((cVar1 != '\0') || (cVar1 = FUN_14008e470(param_2,&DAT_14036087c), cVar1 != '\0')) {
          *(undefined4 *)(param_1 + 0x1b4) = 3;
          goto LAB_140245d0a;
        }
        cVar1 = FUN_14008e470(param_2,&DAT_140360880);
        if (cVar1 != '\0') {
          if (DAT_14040b7b0 < 24.9891) {
            DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
          }
          *(undefined4 *)(param_1 + 0x1b4) = 0x15;
          *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
          DAT_14040b7b0 = DAT_14040b7b0 + 219359.0;
          return *(longlong *)(param_2 + 0x10) == 4;
        }
        cVar1 = FUN_14008e470(param_2,&DAT_140360888);
        if ((cVar1 == '\0') && (cVar1 = FUN_14008e470(param_2,&DAT_14036088c), cVar1 == '\0')) {
          cVar1 = FUN_14008e470(param_2,&DAT_140360890);
          if ((cVar1 != '\0') ||
             ((cVar1 = FUN_14008e470(param_2,&DAT_140360894), cVar1 != '\0' ||
              (cVar1 = FUN_14008e470(param_2,&DAT_140360898), cVar1 != '\0')))) {
            DAT_14040b7b0 = DAT_14040b7b0 + 3.0;
            *(undefined4 *)(param_1 + 0x1b4) = 9;
            *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
            DAT_14040b7ac = DAT_14040b7ac + 1;
            if (*(longlong *)(param_2 + 0x10) == 3) {
              DAT_14040b7b0 = DAT_14040b7b0 + 3.0;
              return true;
            }
            return false;
          }
          cVar1 = FUN_14008e470(param_2,&DAT_14036089c);
          if (cVar1 == '\0') {
            cVar1 = FUN_14008e470(param_2,&DAT_1403608a0);
            if ((cVar1 == '\0') && (cVar1 = FUN_14008e470(param_2,&DAT_1403608a4), cVar1 == '\0')) {
              if (*(int *)(param_1 + 0x1b4) != 0) {
                return false;
              }
              *(undefined4 *)(param_1 + 0x1b4) = 6;
              *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
              return false;
            }
            *(undefined4 *)(param_1 + 0x1b4) = 10;
          }
          else {
            *(undefined4 *)(param_1 + 0x1b4) = 0;
          }
          goto LAB_140245d0a;
        }
        *(undefined4 *)(param_1 + 0x1b4) = 4;
        *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
        if (*(longlong *)(param_2 + 0x10) != 2) {
          return false;
        }
        fVar2 = 194.953;
      }
      else {
        *(undefined4 *)(param_1 + 0x1b4) = 0xd;
        *(undefined4 *)(param_1 + 0x1b8) = 0x3f800000;
        if (*(longlong *)(param_2 + 0x10) != 2) {
          return false;
        }
        fVar2 = 59.5333;
      }
    }
    else {
      DAT_14040b7b0 = DAT_14040b7b0 + 7.0;
      *(undefined4 *)(param_1 + 0x1b4) = 1;
      *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
      if (*(longlong *)(param_2 + 0x10) != 3) {
        return false;
      }
      fVar2 = 39.4311;
    }
    if (DAT_14040b7b0 < fVar2) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
  }
  else {
    DAT_14040b7ac = DAT_14040b7ac + 1;
    *(undefined4 *)(param_1 + 0x1b4) = 1;
    *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
    if (*(longlong *)(param_2 + 0x10) != 2) {
      return false;
    }
    if (DAT_14040b7b0 < 152.368) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
  }
  return true;
}
