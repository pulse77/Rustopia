void FUN_140afa500(longlong param_1,float *param_2,undefined8 param_3,char param_4,char param_5)

{
  float fVar1;
  float fVar2;
  float fVar3;
  undefined8 uStack_30;
  undefined4 uStack_28;
  undefined2 uStack_24;
  undefined2 uStack_22;
  undefined8 uStack_20;
  undefined8 uStack_18;
  
  if (param_4 == '\0') {
    if (param_5 == '\0') {
      uStack_28 = 0x772e6863;
      uStack_24 = 0x7661;
      uStack_22 = 0;
      uStack_20 = 0xe;
      uStack_18 = 0xf;
      uStack_30 = 0x756f2f6f69647561;
      FUN_140b05ec0(0x756f2f6f69647561,&uStack_30);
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
  fVar3 = -*param_2;
  *param_2 = fVar3;
  if (*(char *)(param_1 + 0x139) == '\0') {
    fVar1 = DAT_14235cb70 - DAT_14235cb7c * 0.5;
    if (fVar3 < 0.0) {
      fVar2 = -fVar1;
      if (fVar3 <= -fVar1) {
        fVar2 = fVar3;
      }
    }
    else {
      fVar2 = fVar1;
      if (fVar1 <= fVar3) {
        fVar2 = fVar3;
      }
    }
    *param_2 = fVar2;
  }
  if (*(float *)(param_1 + 0x3720) - *(float *)(param_1 + 0x372c) * 0.5 != 0.0) {
    FUN_140b106c0(param_1);
  }
  return;
}
