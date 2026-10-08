
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402753f4(int *param_1,longlong param_2,int *param_3,ulonglong param_4,ushort param_5,
                  char param_6)

{
  int *piVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  byte bVar6;
  byte bVar7;
  int *piVar8;
  longlong lVar9;
  char cVar10;
  undefined2 uVar11;
  undefined1 auStack_98 [32];
  int local_78;
  undefined8 *local_70;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined1 local_58;
  ulonglong local_50;

  local_50 = DAT_1403fff60 ^ (ulonglong)auStack_98;
  cVar10 = (char)param_4;
  if (cVar10 == '\0') {
    *param_1 = *(int *)(*param_3 + param_2);
  }
  else {
    *(int *)(*param_3 + param_2) = *param_1;
  }
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    *(undefined2 *)((longlong)param_1 + 0x72) = *(undefined2 *)(iVar3 + param_2);
  }
  else {
    *(undefined2 *)(iVar3 + param_2) = *(undefined2 *)((longlong)param_1 + 0x72);
  }
  iVar3 = *param_3 + 2;
  *param_3 = iVar3;
  bVar6 = *(byte *)(param_1 + 1);
  if (cVar10 == '\0') {
    bVar6 = *(byte *)(iVar3 + param_2);
  }
  else {
    *(byte *)(iVar3 + param_2) = bVar6;
  }
  *param_3 = *param_3 + 1;
  bVar7 = *(byte *)(param_1 + 2);
  param_1[1] = (uint)bVar6;
  if (cVar10 == '\0') {
    bVar7 = *(byte *)(*param_3 + param_2);
  }
  else {
    *(byte *)(*param_3 + param_2) = bVar7;
  }
  *param_3 = *param_3 + 1;
  param_1[2] = (uint)bVar7;
  DAT_14040b9f0 = DAT_14040b9f0 + 1;
  local_68 = 0x5846323938474250;
  uStack_60 = 0x2a43424132383958;
  local_58 = 0;
  if (param_5 < 3) {
    FUN_140093cbc(param_1 + 4,param_2,param_3,param_4);
  }
  else {
    local_70 = &local_68;
    local_78 = *param_1;
    FUN_140093eb8();
  }
  FUN_140093cbc(param_1 + 0xe,param_2,param_3,param_4 & 0xff);
  if (cVar10 == '\0') {
    param_1[0xc] = *(int *)(*param_3 + param_2);
  }
  else {
    *(int *)(*param_3 + param_2) = param_1[0xc];
  }
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  bVar6 = *(byte *)(param_1 + 0x16);
  if (cVar10 == '\0') {
    bVar6 = *(byte *)(iVar3 + param_2);
  }
  else {
    *(byte *)(iVar3 + param_2) = bVar6;
  }
  *param_3 = *param_3 + 1;
  param_1[0x16] = (uint)bVar6;
  if (cVar10 == '\0') {
    param_1[0x17] = *(int *)(*param_3 + param_2);
  }
  else {
    *(int *)(*param_3 + param_2) = param_1[0x17];
  }
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    *(undefined1 *)(param_1 + 0x18) = *(undefined1 *)(iVar3 + param_2);
  }
  else {
    *(char *)(iVar3 + param_2) = (char)param_1[0x18];
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    *(undefined1 *)((longlong)param_1 + 0x61) = *(undefined1 *)(iVar3 + param_2);
  }
  else {
    *(undefined1 *)(iVar3 + param_2) = *(undefined1 *)((longlong)param_1 + 0x61);
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  bVar6 = *(byte *)(param_1 + 0x19);
  if (cVar10 == '\0') {
    bVar6 = *(byte *)(iVar3 + param_2);
  }
  else {
    *(byte *)(iVar3 + param_2) = bVar6;
  }
  *param_3 = *param_3 + 1;
  param_1[0x19] = (uint)bVar6;
  if (cVar10 == '\0') {
    *(undefined1 *)(param_1 + 0x1a) = *(undefined1 *)(*param_3 + param_2);
  }
  else {
    *(char *)(*param_3 + param_2) = (char)param_1[0x1a];
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  bVar6 = *(byte *)(param_1 + 0x1b);
  if (cVar10 == '\0') {
    bVar6 = *(byte *)(iVar3 + param_2);
  }
  else {
    *(byte *)(iVar3 + param_2) = bVar6;
  }
  *param_3 = *param_3 + 1;
  param_1[0x1b] = (uint)bVar6;
  if (cVar10 == '\0') {
    *(undefined1 *)(param_1 + 0x1c) = *(undefined1 *)(*param_3 + param_2);
  }
  else {
    *(char *)(*param_3 + param_2) = (char)param_1[0x1c];
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    param_1[0x2e] = *(int *)(iVar3 + param_2);
  }
  else {
    *(int *)(iVar3 + param_2) = param_1[0x2e];
  }
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  bVar6 = *(byte *)(param_1 + 0x2f);
  if (cVar10 == '\0') {
    bVar6 = *(byte *)(iVar3 + param_2);
  }
  else {
    *(byte *)(iVar3 + param_2) = bVar6;
  }
  *param_3 = *param_3 + 1;
  param_1[0x2f] = (uint)bVar6;
  if (cVar10 == '\0') {
    *(undefined2 *)(param_1 + 0x38) = *(undefined2 *)(*param_3 + param_2);
  }
  else {
    *(short *)(*param_3 + param_2) = (short)param_1[0x38];
  }
  iVar3 = *param_3 + 2;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    *(undefined1 *)((longlong)param_1 + 0xe2) = *(undefined1 *)(iVar3 + param_2);
  }
  else {
    *(undefined1 *)(iVar3 + param_2) = *(undefined1 *)((longlong)param_1 + 0xe2);
  }
  *param_3 = *param_3 + 1;
  FUN_140093cbc(param_1 + 0x3a,param_2,param_3,param_4 & 0xff);
  if (cVar10 == '\0') {
    param_1[0x42] = *(int *)(*param_3 + param_2);
  }
  else {
    *(int *)(*param_3 + param_2) = param_1[0x42];
  }
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    param_1[0x43] = *(int *)(iVar3 + param_2);
  }
  else {
    *(int *)(iVar3 + param_2) = param_1[0x43];
  }
  *param_3 = *param_3 + 4;
  if (3 < param_5) {
    piVar8 = param_1 + 0x50;
    FUN_140093cbc(piVar8,param_2,param_3,param_4 & 0xff);
    piVar1 = param_1 + 0x58;
    FUN_140093cbc(piVar1,param_2,param_3,param_4 & 0xff);
    piVar2 = param_1 + 0x60;
    FUN_140093cbc(piVar2,param_2,param_3,param_4 & 0xff);
    if (4 < param_5) {
      FUN_140093cbc(param_1 + 0x68,param_2,param_3,param_4 & 0xff);
    }
    if ((cVar10 == '\0') && (*(longlong *)(param_1 + 0x54) != 0)) {
      uVar4 = FUN_14026ef54();
      lVar5 = FUN_14026e29c(uVar4,*param_1);
      if ((lVar5 != 0) && ((param_6 == '\0' || (*(char *)(lVar5 + 0x120) != '\0')))) {
        if ((int *)(lVar5 + 8) != piVar8) {
          FUN_140004d38((int *)(lVar5 + 8),piVar8,0,0xffffffffffffffff);
        }
        if ((int *)(lVar5 + 0x28) != piVar1) {
          FUN_140004d38((int *)(lVar5 + 0x28),piVar1,0,0xffffffffffffffff);
        }
        if ((int *)(lVar5 + 0x48) != piVar2) {
          FUN_140004d38((int *)(lVar5 + 0x48),piVar2,0,0xffffffffffffffff);
        }
        if (4 < param_5) {
          if ((int *)(lVar5 + 0x68) != param_1 + 0x68) {
            FUN_140004d38((int *)(lVar5 + 0x68),param_1 + 0x68,0,0xffffffffffffffff);
          }
        }
      }
    }
  }
  lVar5 = 0;
  if (cVar10 == '\0') {
    *(undefined1 *)(param_1 + 0x30) = *(undefined1 *)(*param_3 + param_2);
  }
  else {
    *(char *)(*param_3 + param_2) = (char)param_1[0x30];
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    *(undefined1 *)((longlong)param_1 + 0xc1) = *(undefined1 *)(iVar3 + param_2);
  }
  else {
    *(undefined1 *)(iVar3 + param_2) = *(undefined1 *)((longlong)param_1 + 0xc1);
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    *(undefined1 *)((longlong)param_1 + 0xc2) = *(undefined1 *)(iVar3 + param_2);
  }
  else {
    *(undefined1 *)(iVar3 + param_2) = *(undefined1 *)((longlong)param_1 + 0xc2);
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    *(undefined1 *)((longlong)param_1 + 0xc3) = *(undefined1 *)(iVar3 + param_2);
  }
  else {
    *(undefined1 *)(iVar3 + param_2) = *(undefined1 *)((longlong)param_1 + 0xc3);
  }
  iVar3 = *param_3 + 1;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    param_1[0x31] = *(int *)(iVar3 + param_2);
  }
  else {
    *(int *)(iVar3 + param_2) = param_1[0x31];
  }
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  if (cVar10 == '\0') {
    param_1[0x32] = *(int *)(iVar3 + param_2);
  }
  else {
    *(int *)(iVar3 + param_2) = param_1[0x32];
  }
  uVar11 = 0;
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  if (param_6 == '\0') {
    if (cVar10 == '\0') {
      *(undefined2 *)(param_1 + 0x33) = *(undefined2 *)(iVar3 + param_2);
    }
    else {
      *(short *)(iVar3 + param_2) = (short)param_1[0x33];
    }
    iVar3 = *param_3 + 2;
    *param_3 = iVar3;
    if (cVar10 == '\0') {
      *(undefined2 *)((longlong)param_1 + 0xce) = *(undefined2 *)(iVar3 + param_2);
    }
    else {
      *(undefined2 *)(iVar3 + param_2) = *(undefined2 *)((longlong)param_1 + 0xce);
    }
    iVar3 = *param_3 + 2;
    *param_3 = iVar3;
    if (cVar10 == '\0') {
      *(undefined1 *)(param_1 + 0x36) = *(undefined1 *)(iVar3 + param_2);
    }
    else {
      *(char *)(iVar3 + param_2) = (char)param_1[0x36];
    }
    iVar3 = *param_3 + 1;
    *param_3 = iVar3;
    if (cVar10 == '\0') {
      param_1[0x35] = *(int *)(iVar3 + param_2);
    }
    else {
      *(int *)(iVar3 + param_2) = param_1[0x35];
    }
    iVar3 = *param_3 + 4;
    *param_3 = iVar3;
    if (cVar10 == '\0') {
      *(undefined2 *)(param_1 + 0x2d) = *(undefined2 *)(iVar3 + param_2);
    }
    else {
      *(short *)(iVar3 + param_2) = (short)param_1[0x2d];
    }
    iVar3 = *param_3 + 2;
    *param_3 = iVar3;
    bVar6 = *(byte *)(param_1 + 0x4c);
    if (cVar10 == '\0') {
      bVar6 = *(byte *)(iVar3 + param_2);
    }
    else {
      *(byte *)(iVar3 + param_2) = bVar6;
    }
    *param_3 = *param_3 + 1;
    param_1[0x4c] = (uint)bVar6;
    FUN_140093cbc(param_1 + 0x44,param_2,param_3,param_4 & 0xff);
    piVar8 = param_1 + 0x71;
    DAT_14040b9f4 = DAT_14040b9f4 + 221270.0;
    lVar9 = 2;
    do {
      DAT_14040b9f4 = DAT_14040b9f4 + 1.0;
      if (cVar10 == '\0') {
        *(undefined2 *)((longlong)piVar8 + -2) = *(undefined2 *)(*param_3 + param_2);
      }
      else {
        *(undefined2 *)(*param_3 + param_2) = *(undefined2 *)((longlong)piVar8 + -2);
      }
      *param_3 = *param_3 + 2;
      DAT_14040b9f4 = DAT_14040b9f4 + 45872.7;
      if (cVar10 == '\0') {
        *piVar8 = *(int *)(*param_3 + param_2);
      }
      else {
        *(int *)(*param_3 + param_2) = *piVar8;
      }
      *param_3 = *param_3 + 4;
      if (cVar10 == '\0') {
        *(undefined1 *)(piVar8 + -1) = *(undefined1 *)(*param_3 + param_2);
      }
      else {
        *(char *)(*param_3 + param_2) = (char)piVar8[-1];
      }
      *param_3 = *param_3 + 1;
      if (DAT_14040b9f4 < 44.1014) {
        DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
      }
      if (cVar10 == '\0') {
        *(undefined1 *)((longlong)piVar8 + -3) = *(undefined1 *)(*param_3 + param_2);
      }
      else {
        *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)((longlong)piVar8 + -3);
      }
      *param_3 = *param_3 + 1;
      if (cVar10 == '\0') {
        *(undefined1 *)(piVar8 + 1) = *(undefined1 *)(*param_3 + param_2);
      }
      else {
        *(char *)(*param_3 + param_2) = (char)piVar8[1];
      }
      *param_3 = *param_3 + 1;
      piVar8 = piVar8 + 3;
      lVar9 = lVar9 + -1;
    } while (lVar9 != 0);
    if (cVar10 == '\0') {
      param_1[0x4e] = *(int *)(*param_3 + param_2);
    }
    else {
      *(int *)(*param_3 + param_2) = param_1[0x4e];
    }
    iVar3 = *param_3 + 4;
    *param_3 = iVar3;
    if (cVar10 == '\0') {
      param_1[3] = *(int *)(iVar3 + param_2);
    }
    else {
      *(int *)(iVar3 + param_2) = param_1[3];
    }
    *param_3 = *param_3 + 4;
    iVar3 = FUN_1402d3d58();
    if (iVar3 % 100 == 0x38) {
      DAT_14040b9f4 = DAT_14040b9f4 + (float)(int)DAT_14040b9ec;
    }
    if (5 < param_5) {
      lVar9 = 8;
      do {
        FUN_140093cbc((longlong)param_1 + lVar5 + 0x1e0,param_2,param_3,param_4 & 0xff);
        lVar5 = lVar5 + 0x20;
        lVar9 = lVar9 + -1;
      } while (lVar9 != 0);
      if (cVar10 == '\0') {
        param_1[0xb8] = *(int *)(*param_3 + param_2);
      }
      else {
        *(int *)(*param_3 + param_2) = param_1[0xb8];
      }
      *param_3 = *param_3 + 4;
    }
  }
  else {
    if (cVar10 == '\0') {
      uVar11 = *(undefined2 *)(iVar3 + param_2);
    }
    else {
      *(undefined2 *)(iVar3 + param_2) = 0;
    }
    *param_3 = *param_3 + 2;
    DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
    if (cVar10 != '\0') {
      *(undefined2 *)(*param_3 + param_2) = uVar11;
    }
    *param_3 = *param_3 + 2;
  }
  if (cVar10 == '\0') {
    param_1[0x34] = *(int *)(*param_3 + param_2);
  }
  else {
    *(int *)(*param_3 + param_2) = param_1[0x34];
  }
  iVar3 = *param_3 + 4;
  *param_3 = iVar3;
  if (6 < param_5) {
    if (cVar10 == '\0') {
      param_1[0xb9] = *(int *)(iVar3 + param_2);
    }
    else {
      *(int *)(iVar3 + param_2) = param_1[0xb9];
    }
    *param_3 = *param_3 + 4;
    FUN_140093cbc(param_1 + 0xba,param_2,param_3,param_4 & 0xff);
    if (7 < param_5) {
      FUN_140093cbc(param_1 + 0xca,param_2,param_3,param_4 & 0xff);
      FUN_140093cbc(param_1 + 0xc2,param_2,param_3,param_4 & 0xff);
      if (cVar10 == '\0') {
        *(undefined8 *)(param_1 + 0xd2) = *(undefined8 *)(*param_3 + param_2);
      }
      else {
        *(undefined8 *)(*param_3 + param_2) = *(undefined8 *)(param_1 + 0xd2);
      }
      *param_3 = *param_3 + 8;
      DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
    }
  }
  if (8 < param_5) {
    if (cVar10 == '\0') {
      param_1[0x1d] = *(int *)(*param_3 + param_2);
    }
    else {
      *(int *)(*param_3 + param_2) = param_1[0x1d];
    }
    *param_3 = *param_3 + 4;
    piVar8 = param_1 + 0x1e;
    iVar3 = *param_3;
    lVar5 = 0xf;
    do {
      if (cVar10 == '\0') {
        *piVar8 = *(int *)(iVar3 + param_2);
      }
      else {
        *(int *)(iVar3 + param_2) = *piVar8;
      }
      *param_3 = *param_3 + 4;
      piVar8 = piVar8 + 1;
      iVar3 = *param_3;
      lVar5 = lVar5 + -1;
    } while (lVar5 != 0);
  }
  if (9 < param_5) {
    if (cVar10 == '\0') {
      param_1[0xd4] = *(int *)(*param_3 + param_2);
    }
    else {
      *(int *)(*param_3 + param_2) = param_1[0xd4];
    }
    iVar3 = *param_3 + 4;
    *param_3 = iVar3;
    if (cVar10 == '\0') {
      param_1[0xd5] = *(int *)(iVar3 + param_2);
    }
    else {
      *(int *)(iVar3 + param_2) = param_1[0xd5];
    }
    *param_3 = *param_3 + 4;
  }
  if (10 < param_5) {
    FUN_140093cbc(param_1 + 0xd6,param_2,param_3,param_4 & 0xff);
  }
  param_1[0x76] =
       (int)(char)param_1[0x1a] + param_1[1] * 2 + (uint)*(ushort *)((longlong)param_1 + 0x72) +
       param_1[2] + param_1[0x1b] + *param_1 + _DAT_14040b9e8;
  return;
}
