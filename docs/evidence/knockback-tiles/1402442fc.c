undefined8 FUN_1402442fc(longlong param_1,longlong param_2,undefined8 param_3,float *param_4)

{
  int iVar1;
  ushort uVar2;
  short sVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 uVar6;
  undefined1 uVar7;
  undefined4 *puVar8;
  float fVar9;
  undefined1 local_res8 [8];
  undefined1 local_28 [16];
  
  if (DAT_14040b7b0 < 113.02) {
    DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
  }
  if ((*(byte *)(param_1 + 0x230) & 1) == 0) {
    uVar2 = FUN_140292ca0(param_2);
    lVar4 = FUN_1400a20d8();
    puVar8 = (undefined4 *)((ulonglong)uVar2 * 0x378 + *(longlong *)(lVar4 + 8));
    FUN_1402516cc(param_1,puVar8);
    FUN_140251c90(param_1,param_2);
    iVar1 = puVar8[1];
    if ((((iVar1 != 6) &&
         ((((uint)puVar8[0x1d] >> 0xf & 1) == 0 || ((*(byte *)(param_2 + 8) >> 6 & 1) == 0)))) &&
        ((iVar1 != 0x2d || ((*(byte *)(param_2 + 8) >> 6 & 1) == 0)))) ||
       ((*(uint *)(param_1 + 0x230) >> 10 & 1) != 0)) {
      if ((((((iVar1 == 0x10) || (iVar1 == 0x19)) ||
            (uVar2 = *(ushort *)(param_2 + 8), (uVar2 >> 0xc & 1) != 0)) ||
           ((iVar1 == 0x7e && ((uVar2 >> 6 & 1) != 0)))) ||
          ((iVar1 == 0x46 && (((byte)uVar2 >> 6 & 1) != 0)))) &&
         ((*(uint *)(param_1 + 0x230) >> 9 & 1) == 0)) {
        DAT_14040b7ac = DAT_14040b7ac + 0x5f;
        uVar7 = 0;
        if ((puVar8[1] == 0x10) || ((*(ushort *)(param_2 + 8) >> 0xc & 1) != 0)) {
          uVar7 = 1;
        }
        FUN_14024465c(param_1,param_3,param_4,uVar7);
      }
      else {
        if (iVar1 != 0x18) {
          if ((iVar1 != 7) && (iVar1 != 0x6c)) {
            sVar3 = FUN_140292ca0(param_2);
            if (sVar3 != 0xdaa) {
              return 1;
            }
            if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) {
              return 1;
            }
          }
          if (*(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5 <= 0.0) {
            return 1;
          }
          if (*param_4 < 0.0) {
            return 1;
          }
          lVar4 = FUN_140255c84(param_1,local_28);
          lVar5 = FUN_14028f8e4(param_2,local_res8);
          if (*(float *)(lVar5 + 4) < *(float *)(lVar4 + 0xc)) {
            return 1;
          }
          *param_4 = -(DAT_14040b858 - DAT_14040b864 * 0.5);
          if (puVar8[1] == 0x6c) {
            DAT_14040b7ac = DAT_14040b7ac + 0x42;
            *(undefined1 *)(param_1 + 0x1c00) = 1;
            fVar9 = *(float *)(param_1 + 0x1604) / (DAT_14040b7b8 - DAT_14040b7c4 * 0.5);
            *(float *)(param_1 + 0x1c04) = fVar9 * fVar9;
            DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
            fVar9 = *(float *)(param_1 + 0x1c04) * 1.5 * *param_4;
            *param_4 = fVar9;
            if (-531.25 < fVar9) {
              *param_4 = -531.25;
              DAT_14040b7ac = DAT_14040b7ac + 1;
            }
            if ((*(char *)(param_1 + 0x1d8) != '\0') &&
               (*param_4 <= -10000.0 && *param_4 != -10000.0)) {
              *param_4 = -10000.0;
            }
          }
          FUN_1402504f0(param_1,*puVar8,*(undefined1 *)(param_2 + 10),*(undefined1 *)(param_2 + 0xb)
                       );
          *(undefined1 *)(param_1 + 0x184) = 0;
          if (*(char *)(param_1 + 0x165c) == '\x03') {
            *(undefined1 *)(param_1 + 0x165c) = 0;
          }
          sVar3 = FUN_140292ca0(param_2);
          if (sVar3 != 0xdaa) {
            return 0;
          }
          FUN_140292c44(param_2,0x40);
          if (DAT_14040b7b0 < 189.378) {
            DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
          }
          uVar6 = FUN_1400a6e70();
          FUN_1401a98c0(uVar6,param_2);
          return 0;
        }
        DAT_14040b7ac = DAT_14040b7ac + 0x3e;
        FUN_140250794(param_1,param_2,param_3,param_4);
      }
      return 0;
    }
    FUN_140247398(param_1,param_2);
  }
  return 1;
}
