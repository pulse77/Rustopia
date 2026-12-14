void FUN_140255f80(longlong *param_1,float param_2,float param_3,undefined8 param_4,
                  undefined8 param_5)

{
  float fVar1;
  char cVar2;
  undefined8 uVar3;
  longlong lVar4;
  ulonglong uVar5;
  uint uVar6;
  float fVar7;
  float fVar8;
  undefined8 uVar9;
  longlong local_50;
  longlong lStack_48;
  longlong local_40;
  
  uVar9 = 0xfffffffffffffffe;
  fVar1 = *(float *)(param_1 + 0x27);
  fVar7 = floorf(param_2 + *(float *)((longlong)param_1 + 0x134) + 0.5);
  fVar8 = floorf(param_3 + fVar1 + 0.5);
  local_50 = 0;
  lStack_48 = 0;
  local_40 = 0;
  fVar1 = *(float *)(param_1 + 1);
  uVar3 = FUN_1401b4bb8();
  FUN_14029ff40(uVar3,fVar7 + fVar1,*(undefined4 *)((longlong)param_1 + 0xc),(int)param_1[2],
                *(undefined4 *)((longlong)param_1 + 0x14),&local_50,uVar9);
  uVar6 = 0;
  if (lStack_48 - local_50 >> 3 != 0) {
    uVar5 = 0;
    do {
      cVar2 = (**(code **)(*param_1 + 0x40))
                        (param_1,*(undefined8 *)(local_50 + uVar5 * 8),param_4,param_5);
      if (cVar2 == '\0') break;
      uVar6 = uVar6 + 1;
      uVar5 = (ulonglong)uVar6;
    } while (uVar5 < (ulonglong)(lStack_48 - local_50 >> 3));
  }
  lStack_48 = local_50;
  uVar3 = FUN_1400a6e70();
  lVar4 = FUN_1401a9658(uVar3);
  FUN_1401a0ad0(lVar4 + 0x2448,param_4,param_5);
  uVar3 = FUN_1400a6e70();
  lVar4 = FUN_1401a9658(uVar3);
  FUN_14019e660(lVar4 + 0x2468,param_4,param_5);
  if ((fVar8 == 0.0) && (cVar2 = (**(code **)(*param_1 + 0x38))(param_1), cVar2 != '\0')) {
    fVar8 = 1.0;
    DAT_14040b93c = DAT_14040b93c + 258035.0;
  }
  fVar1 = *(float *)((longlong)param_1 + 0xc);
  uVar3 = FUN_1401b4bb8();
  FUN_14029ff40(uVar3,(int)param_1[1],fVar8 + fVar1,(int)param_1[2],
                *(undefined4 *)((longlong)param_1 + 0x14),&local_50);
  uVar6 = 0;
  if (lStack_48 - local_50 >> 3 != 0) {
    uVar5 = 0;
    do {
      cVar2 = (**(code **)(*param_1 + 0x48))
                        (param_1,*(undefined8 *)(local_50 + uVar5 * 8),param_4,param_5);
      if (cVar2 == '\0') break;
      uVar6 = uVar6 + 1;
      uVar5 = (ulonglong)uVar6;
    } while (uVar5 < (ulonglong)(lStack_48 - local_50 >> 3));
  }
  if (local_50 != 0) {
    FUN_140004184(local_50,local_40 - local_50 >> 3,8);
  }
  return;
}
