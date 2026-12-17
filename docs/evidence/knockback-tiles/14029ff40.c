undefined1
FUN_14029ff40(undefined8 param_1,float param_2,float param_3,float param_4,float param_5,
             undefined8 param_6)

{
  longlong lVar1;
  longlong *plVar2;
  undefined1 uVar3;
  short sVar4;
  longlong *plVar5;
  undefined1 uVar6;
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
  DAT_14050be48 = DAT_14050be48 + 7.0;
  local_80 = (longlong *)0x0;
  plStack_78 = (longlong *)0x0;
  local_70 = 0;
  DAT_14050be44 = DAT_14050be44 + 2;
  local_98 = param_2;
  local_94 = param_3;
  FUN_1402a020c(param_1,&local_98,&local_80);
  plVar2 = local_80;
  uVar6 = 0;
  DAT_14050be44 = DAT_14050be44 + 0x5d;
  plVar5 = local_80;
  uVar3 = 0;
  if (local_80 != plStack_78) {
    do {
      uVar6 = uVar3;
      lVar1 = *plVar5;
      local_a8[0] = lVar1;
      sVar4 = FUN_140292ca0(lVar1);
      if ((sVar4 == 0) && ((*(ushort *)(lVar1 + 8) >> 0xc & 1) == 0)) {
        DAT_14050be44 = DAT_14050be44 + 1;
      }
      else {
        fVar7 = (float)*(byte *)(lVar1 + 10) * 32.0;
        fVar8 = (float)*(byte *)(lVar1 + 0xb) * 32.0;
        DAT_14050be44 = DAT_14050be44 + 1;
        DAT_14050be48 = DAT_14050be48 + 0.0;
        if ((fVar7 < param_2 + param_4) &&
           (((param_2 < fVar7 + 32.0 && (fVar8 < param_3 + param_5)) && (param_3 < fVar8 + 32.0))))
        {
          FUN_14029dc4c(param_6,local_a8);
          DAT_14050be48 = DAT_14050be48 + 6.0;
          uVar6 = 1;
        }
        DAT_14050be48 = DAT_14050be48 + 3.0;
      }
      plVar5 = plVar5 + 1;
      uVar3 = uVar6;
    } while (plVar5 != plStack_78);
  }
  if (plVar2 != (longlong *)0x0) {
    FUN_140004184(plVar2,local_70 - (longlong)plVar2 >> 3,8);
  }
  return uVar6;
}
