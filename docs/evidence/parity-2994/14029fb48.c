
longlong FUN_14029fb48(longlong param_1,float param_2,float param_3,float param_4,float param_5,
                      undefined4 param_6,char param_7)

{
  longlong *plVar1;
  char cVar2;
  longlong *plVar3;
  longlong lVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float local_90;
  float local_8c;
  float local_88;
  float local_84;
  longlong *local_78;
  longlong *plStack_70;
  longlong local_68;
  
  local_88 = param_2 + param_4 + 32.0;
  local_84 = param_3 + param_5 + 32.0;
  local_78 = (longlong *)0x0;
  plStack_70 = (longlong *)0x0;
  local_68 = 0;
  local_90 = param_2;
  local_8c = param_3;
  FUN_1402a020c(0,&local_90,&local_78,local_84,0xfffffffffffffffe);
  plVar1 = local_78;
  if (DAT_14050be48 < 124.966) {
    DAT_14050be44 = DAT_14050be44 - DAT_14050be40;
  }
  DAT_14050be48 = DAT_14050be48 + 186724.0;
  plVar3 = local_78;
  if (local_78 != plStack_70) {
    do {
      lVar4 = *plVar3;
      cVar2 = FUN_14028e780(lVar4,param_6,*(undefined8 *)(param_1 + 0x30),0);
      if ((cVar2 != '\0') && ((*(int *)(lVar4 + 0x14) != 7 || (param_7 == '\0')))) {
        fVar7 = (float)*(byte *)(lVar4 + 10) * 32.0;
        fVar6 = (float)*(byte *)(lVar4 + 0xb) * 32.0;
        fVar5 = fVar6 + 32.0;
        if (*(int *)(lVar4 + 0x14) == 2) {
          fVar5 = fVar6 + 1.0;
        }
        if ((((fVar7 < param_2 + param_4) && (param_2 < fVar7 + 32.0)) &&
            (fVar6 < param_3 + param_5)) && (param_3 < fVar5)) goto LAB_14029fcda;
        DAT_14050be48 = DAT_14050be48 + 6.0;
      }
      plVar3 = plVar3 + 1;
    } while (plVar3 != plStack_70);
  }
  lVar4 = 0;
LAB_14029fcda:
  if (plVar1 != (longlong *)0x0) {
    FUN_140004184(plVar1,local_68 - (longlong)plVar1 >> 3,8);
  }
  return lVar4;
}

