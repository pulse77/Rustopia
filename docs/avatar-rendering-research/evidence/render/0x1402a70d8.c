
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402a70d8(undefined8 param_1,undefined8 param_2,undefined4 param_3,undefined4 param_4,
                  float *param_5,float *param_6,undefined4 param_7,undefined4 param_8,
                  undefined4 param_9,float *param_10,undefined1 param_11,undefined1 param_12)

{
  float *pfVar1;
  undefined8 uVar2;
  longlong lVar3;
  float local_28;
  float local_24;
  float local_18;
  float local_14;
  
  local_28 = *param_5;
  local_24 = param_5[1];
  uVar2 = FUN_1401b4b80();
  FUN_1402a6e80(uVar2,&param_5,&local_28);
  lVar3 = FUN_1401b4b80();
  pfVar1 = param_6;
  *param_6 = *(float *)(lVar3 + 0x20) * *param_6;
  _DAT_14050be80 = _DAT_14050be80 + 1;
  lVar3 = FUN_1401b4b80();
  pfVar1[1] = *(float *)(lVar3 + 0x24) * pfVar1[1];
  lVar3 = FUN_1401b4b80();
  local_28 = *(float *)(lVar3 + 0x20) * *param_10;
  local_24 = *(float *)(lVar3 + 0x24) * param_10[1];
  local_18 = *pfVar1;
  local_14 = pfVar1[1];
  FUN_14008297c(param_2,param_5._0_4_,param_5._4_4_,param_3,param_4,&local_18,param_7,param_8,
                param_9,&local_28,param_11,param_12,0);
  return;
}


