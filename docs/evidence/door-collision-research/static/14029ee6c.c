void FUN_14029ee6c(longlong param_1,longlong param_2,int *param_3,char param_4,char param_5,
                  undefined2 param_6)

{
  longlong *plVar1;
  ushort uVar2;
  char cVar3;
  short sVar4;
  longlong lVar5;
  undefined8 uVar6;
  uint uVar7;
  longlong lVar8;
  longlong lVar9;
  ulonglong local_res8;
  
  DAT_14050be44 = DAT_14050be44 + 0xb;
  lVar8 = 0;
  if (param_4 == '\0') {
    *(undefined4 *)(param_1 + 8) = *(undefined4 *)(*param_3 + param_2);
  }
  else {
    *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 8);
  }
  *param_3 = *param_3 + 4;
  if (param_4 == '\0') {
    *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
  }
  else {
    *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
  }
  *param_3 = *param_3 + 4;
  plVar1 = (longlong *)(param_1 + 0x18);
  DAT_14050be48 = DAT_14050be48 + 8.0;
  uVar7 = (uint)(*(longlong *)(param_1 + 0x20) - *plVar1 >> 7);
  if (param_4 == '\0') {
    uVar7 = *(uint *)(*param_3 + param_2);
  }
  else {
    *(uint *)(*param_3 + param_2) = uVar7;
  }
  *param_3 = *param_3 + 4;
  if ((int)uVar7 < 0xfe02) {
    FUN_1402a3ae4(plVar1,(longlong)(int)uVar7);
    *(undefined2 *)(param_1 + 0x10) = 0;
    if (0 < (int)uVar7) {
      local_res8 = (ulonglong)uVar7;
      lVar9 = lVar8;
      do {
        sVar4 = FUN_140292ca0(*plVar1 + lVar9);
        if (((sVar4 == 0x654) && (param_4 == '\0')) && (param_5 == '\0')) {
          DAT_14050be44 = DAT_14050be44 + 0x24;
          FUN_140292d00(*plVar1 + lVar9,0x652);
          FUN_14028e2cc(*plVar1 + lVar9,param_2,param_3,0,*(undefined8 *)(param_1 + 0x30),0,param_6)
          ;
          uVar6 = 0x654;
LAB_14029efce:
          FUN_140292d00(*plVar1 + lVar9,uVar6);
LAB_14029f165:
          cVar3 = FUN_14027c9d8(*(undefined2 *)(*plVar1 + 6 + lVar8));
          if (cVar3 != '\0') {
            DAT_14050be44 = DAT_14050be44 + 0x61;
            *(undefined4 *)(*plVar1 + 0x40 + lVar8) = 0x3f800000;
            *(undefined4 *)(*plVar1 + 0x44 + lVar8) = 0x3f800000;
          }
        }
        else {
          sVar4 = FUN_140292ca0(*plVar1 + lVar9);
          if (((sVar4 == 0x658) && (param_4 == '\0')) && (param_5 == '\0')) {
            FUN_140292d00(*plVar1 + lVar9,0x656);
            FUN_14028e2cc(*plVar1 + lVar9,param_2,param_3,0,*(undefined8 *)(param_1 + 0x30),0,
                          param_6);
            uVar6 = 0x658;
            goto LAB_14029efce;
          }
          sVar4 = FUN_140292ca0(*plVar1 + lVar9);
          if (((sVar4 == 0x176a) && (param_4 == '\0')) && (param_5 == '\0')) {
            FUN_140292d00(*plVar1 + lVar9,0x1768);
            FUN_14028e2cc(*plVar1 + lVar9,param_2,param_3,0,*(undefined8 *)(param_1 + 0x30),0,
                          param_6);
            uVar6 = 0x176a;
            goto LAB_14029efce;
          }
          if (DAT_14050be48 < 40.0992) {
            DAT_14050be44 = DAT_14050be44 - DAT_14050be40;
          }
          sVar4 = FUN_140292ca0(*plVar1 + lVar9);
          if (sVar4 == 0x95e) {
            if (param_5 == '\0') {
              FUN_140292d00(*plVar1 + lVar9,0);
              goto LAB_14029f0df;
            }
          }
          else {
LAB_14029f0df:
            if (param_5 == '\0') {
              sVar4 = FUN_140292ca0(*plVar1 + lVar9);
              if (sVar4 != 0x10c8) {
                sVar4 = FUN_140292ca0(*plVar1 + lVar9);
                if (sVar4 != 0x114e) {
                  sVar4 = FUN_140292ca0(*plVar1 + lVar9);
                  if (sVar4 != 0x1150) goto LAB_14029f132;
                }
              }
              FUN_140292c44(*plVar1 + lVar9,0x40);
            }
          }
LAB_14029f132:
          FUN_14028e2cc(*plVar1 + lVar9,param_2,param_3,param_4,*(undefined8 *)(param_1 + 0x30),
                        param_5,param_6);
          if (param_4 == '\0') goto LAB_14029f165;
        }
        uVar2 = *(ushort *)(*plVar1 + 4 + lVar8);
        lVar5 = FUN_1400a20d8();
        if ((*(int *)((ulonglong)uVar2 * 0x378 + 4 + *(longlong *)(lVar5 + 8)) == 3) &&
           (param_4 == '\0')) {
          DAT_14050be48 = DAT_14050be48 + 201917.0;
          FUN_140292c44(*plVar1 + lVar9);
        }
        if (((byte)((ushort)*(undefined2 *)(*plVar1 + 8 + lVar8) >> 0xc) & 1) != 0) {
          *(short *)(param_1 + 0x10) = *(short *)(param_1 + 0x10) + 1;
        }
        lVar9 = lVar9 + 0x80;
        lVar8 = lVar8 + 0x80;
        local_res8 = local_res8 - 1;
      } while (local_res8 != 0);
    }
  }
  else {
    FUN_1400067fc("Map wants to load %d tiles?  <vader> NOOOOoooo",uVar7);
  }
  return;
}
