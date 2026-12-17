void FUN_140afa620(longlong param_1,float *param_2,float *param_3,char param_4,char param_5)

{
  float fVar1;
  float fVar2;
  float fVar3;
  undefined8 uStack_68;
  undefined4 uStack_60;
  undefined2 uStack_5c;
  undefined2 uStack_5a;
  undefined8 uStack_58;
  undefined8 uStack_50;
  
  if (*(float *)(param_1 + 0x1d4) - *(float *)(param_1 + 0x1e0) * 0.5 <= 0.0) {
    fVar1 = -(DAT_14235cb80 - DAT_14235cb8c * 0.5) * 0.0625;
  }
  else if (*param_3 < 0.0) {
    fVar1 = *param_3 * -1.0;
  }
  else {
    fVar1 = -(DAT_14235cb80 - DAT_14235cb8c * 0.5);
  }
  *param_3 = fVar1;
  *(undefined1 *)(param_1 + 0xe0) = 0;
  if (param_4 == '\0') {
    if (param_5 == '\0') {
      uStack_60 = 0x772e6863;
      uStack_5c = 0x7661;
      uStack_5a = 0;
      uStack_58 = 0xe;
      uStack_50 = 0xf;
      uStack_68 = 0x756f2f6f69647561;
      FUN_140b05ec0(0x756f2f6f69647561,&uStack_68);
      if (*(longlong *)(param_1 + 0x128) == 0) {
        *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x10000;
      }
      FUN_1409b8f00(param_1 + 0x368,1);
    }
    else {
      FUN_140afafe0();
    }
  }
  else {
    FUN_140afd0c0();
  }
  fVar1 = *param_2;
  if (fVar1 == 0.0) {
    if (*(char *)(param_1 + 0x61) == '\0') {
      fVar1 = 1.0;
      *param_2 = 1.0;
    }
    else {
      *param_2 = -1.0;
      fVar1 = -1.0;
    }
  }
  fVar2 = DAT_14235cb70 - DAT_14235cb7c * 0.5;
  if (fVar1 < 0.0) {
    fVar3 = -fVar2;
    if (fVar1 <= -fVar2) {
      fVar3 = fVar1;
    }
  }
  else {
    fVar3 = fVar2;
    if (fVar2 <= fVar1) {
      fVar3 = fVar1;
    }
  }
  *param_2 = fVar3;
  *(undefined1 *)(param_1 + 0x139) = 1;
  if (*(float *)(param_1 + 0x3720) - *(float *)(param_1 + 0x372c) * 0.5 != 0.0) {
    FUN_140b106c0(param_1);
  }
  return;
}
