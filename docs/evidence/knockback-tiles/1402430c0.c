void FUN_1402430c0(longlong param_1,longlong param_2)

{
  float fVar1;
  float fVar2;
  
  *(undefined4 *)(param_2 + 0x18) = *(undefined4 *)(param_1 + 8);
  *(undefined4 *)(param_2 + 0x1c) = *(undefined4 *)(param_1 + 0xc);
  fVar2 = floorf(*(float *)(param_2 + 0x18) + 0.5);
  *(float *)(param_2 + 0x18) = fVar2;
  fVar2 = floorf(*(float *)(param_2 + 0x1c) + 0.5);
  *(float *)(param_2 + 0x1c) = fVar2;
  fVar2 = *(float *)(param_1 + 0x1a8);
  fVar1 = *(float *)(param_1 + 0x19c);
  *(float *)(param_2 + 0x20) = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
  *(float *)(param_2 + 0x24) = fVar1 - fVar2 * 0.5;
  if (*(char *)(param_1 + 0x131) != '\0') {
    *(uint *)(param_2 + 0xc) = *(uint *)(param_2 + 0xc) | 0x10;
  }
  if (*(char *)(param_1 + 0x184) != '\0') {
    if (DAT_14040b7b0 < 46.9011) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    if (*(char *)(param_1 + 0x165c) == '\x13') {
      *(uint *)(param_2 + 0xc) = *(uint *)(param_2 + 0xc) | 0x200000;
    }
    else {
      *(uint *)(param_2 + 0xc) = *(uint *)(param_2 + 0xc) & 0xffdfffff;
    }
    *(uint *)(param_2 + 0xc) = *(uint *)(param_2 + 0xc) | 0x20;
  }
  if (*(char *)(param_1 + 0x185) != '\0') {
    *(uint *)(param_2 + 0xc) = *(uint *)(param_2 + 0xc) | 0x20000;
  }
  *(uint *)(param_2 + 0xc) = *(uint *)(param_2 + 0xc) | *(uint *)(param_1 + 0x1dc);
  *(undefined4 *)(param_2 + 0x2c) = *(undefined4 *)(param_1 + 0x178);
  *(undefined4 *)(param_2 + 0x30) = *(undefined4 *)(param_1 + 0x17c);
  DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
  *(undefined4 *)(param_2 + 0x14) = *(undefined4 *)(param_1 + 0x224);
  *(undefined4 *)(param_1 + 0x1dc) = 0;
  DAT_14040b7b0 = DAT_14040b7b0 + 63220.4;
  *(undefined4 *)(param_1 + 0x178) = 0xffffffff;
  *(undefined4 *)(param_1 + 0x17c) = 0xffffffff;
  *(undefined4 *)(param_1 + 0x224) = 0;
  return;
}
