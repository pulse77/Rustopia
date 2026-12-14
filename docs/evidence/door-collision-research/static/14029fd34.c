void FUN_14029fd34(longlong param_1,float param_2,float param_3,float param_4,float param_5,
                  undefined8 param_6,undefined4 param_7,int param_8,int param_9)

{
  ushort uVar1;
  longlong lVar2;
  longlong *plVar3;
  char cVar4;
  longlong lVar5;
  longlong *plVar6;
  float fVar7;
  float fVar8;
  longlong local_a8 [2];
  float local_98;
  float local_94;
  float local_90;
  float local_8c;
  longlong *local_80;
  longlong *plStack_78;
  longlong local_70;
  
  local_a8[1] = 0xfffffffffffffffe;
  local_90 = param_2 + param_4 + 32.0;
  local_8c = param_3 + param_5 + 32.0;
  local_80 = (longlong *)0x0;
  plStack_78 = (longlong *)0x0;
  local_70 = 0;
  local_98 = param_2;
  local_94 = param_3;
  FUN_1402a020c(param_1,&local_98,&local_80);
  plVar3 = local_80;
  DAT_14050be48 = DAT_14050be48 + 6.0;
  plVar6 = local_80;
  if (local_80 != plStack_78) {
    do {
      lVar2 = *plVar6;
      DAT_14050be48 = DAT_14050be48 + 1210.93;
      local_a8[0] = lVar2;
      cVar4 = FUN_14028e780(lVar2,param_7,*(undefined8 *)(param_1 + 0x30),0);
      if (((cVar4 != '\0') ||
          ((((uVar1 = *(ushort *)(lVar2 + 4), lVar5 = FUN_1400a20d8(),
             *(int *)((ulonglong)uVar1 * 0x378 + 0x6c + *(longlong *)(lVar5 + 8)) == 5 &&
             ((param_8 < 1 || ((*(byte *)(lVar2 + 8) >> 5 & 1) != 0)))) &&
            ((-1 < param_8 || ((*(byte *)(lVar2 + 8) >> 5 & 1) == 0)))) && (param_8 != 0)))) &&
         ((param_9 < 0 || (*(int *)(lVar2 + 0x14) != 7)))) {
        fVar7 = (float)*(byte *)(lVar2 + 10) * 32.0;
        fVar8 = (float)*(byte *)(lVar2 + 0xb) * 32.0;
        if ((fVar7 < param_2 + param_4) &&
           (((param_2 < fVar7 + 32.0 && (fVar8 < param_3 + param_5)) && (param_3 < fVar8 + 32.0))))
        {
          FUN_14029dc4c(param_6,local_a8);
        }
      }
      plVar6 = plVar6 + 1;
    } while (plVar6 != plStack_78);
  }
  if (plVar3 != (longlong *)0x0) {
    FUN_140004184(plVar3,local_70 - (longlong)plVar3 >> 3,8);
  }
  return;
}
