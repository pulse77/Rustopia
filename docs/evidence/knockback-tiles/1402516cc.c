void FUN_1402516cc(longlong param_1,int *param_2)

{
  bool bVar1;
  char cVar2;
  undefined8 uVar3;
  float local_28;
  float local_24;
  undefined4 local_18;
  undefined4 local_14;
  
  if (DAT_14040b7b0 < 163.822) {
    DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
  }
  if (param_2 != (int *)0x0) {
    bVar1 = false;
    if ((*param_2 == 0xa2) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x1c6) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x4ca) && (param_2[1] != 0x2d)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x5f0) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x6aa) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x74e) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x7c6) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x7d8) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x8b2) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x8e4) && (param_2[1] != 6)) {
      bVar1 = true;
    }
    if ((*param_2 == 4) && (param_2[1] != 0x10)) {
      bVar1 = true;
    }
    if ((*param_2 == 1000) && (param_2[1] != 0x10)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x468) && (param_2[1] != 0x10)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x65e) && (param_2[1] != 0x10)) {
      bVar1 = true;
    }
    if ((*param_2 == 0xcd4) && (param_2[1] != 0x46)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x20e) && (param_2[1] != 0x18)) {
      bVar1 = true;
    }
    if ((*param_2 == 0xc2) && (param_2[1] != 7)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x270) && (param_2[1] != 7)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x3ea) && (param_2[1] != 7)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x6ee) && (param_2[1] != 7)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x3d2) && (param_2[1] != 0x1d)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x540) && (param_2[1] != 0x1d)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x14a) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x2d6) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x30a) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x386) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x5f2) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x62a) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if ((*param_2 == 0x668) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if ((*param_2 == 0xa08) && (param_2[1] != 0x19)) {
      bVar1 = true;
    }
    if (bVar1) {
      cVar2 = FUN_1402470e0(param_1);
      if (cVar2 != '\0') {
        local_28 = (float)param_2[1];
        local_24 = (float)*(ushort *)((longlong)param_2 + 0x72);
        local_18 = *(undefined4 *)(param_1 + 8);
        local_14 = *(undefined4 *)(param_1 + 0xc);
        uVar3 = FUN_1400a6e70();
        FUN_1401aa9f8(uVar3,&local_18,&local_28,5,*param_2);
      }
    }
  }
  return;
}
