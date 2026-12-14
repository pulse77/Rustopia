/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined4 * FUN_14029ae54(longlong param_1,undefined4 *param_2,undefined8 *param_3)

{
  ulonglong *puVar1;
  ulonglong uVar2;
  bool bVar3;
  longlong *plVar4;
  char cVar5;
  short sVar6;
  int iVar7;
  undefined8 *_Buf1;
  undefined8 *_Buf2;
  longlong *plVar8;
  longlong *plVar9;
  ulonglong _Size;
  longlong *plVar10;
  undefined1 auStack_a8 [32];
  longlong *local_88;
  undefined8 local_80;
  undefined8 *local_78;
  undefined8 local_70 [3];
  ulonglong local_58;
  ulonglong local_50;
  
  local_80 = 0xfffffffffffffffe;
  local_50 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  plVar8 = (longlong *)0x0;
  local_88 = (longlong *)((ulonglong)local_88 & 0xffffffff00000000);
  local_78 = param_3;
  if (*(longlong *)(param_1 + 200) == 0) {
    *param_2 = 0x43480000;
    param_2[1] = 0x43480000;
    uVar2 = param_3[3];
    goto joined_r0x00014029b11d;
  }
  plVar9 = (longlong *)**(longlong **)(param_1 + 0xc0);
  local_88 = (longlong *)0x0;
  plVar10 = plVar8;
  if (plVar9 == *(longlong **)(param_1 + 0xc0)) {
LAB_14029b0d9:
    DAT_14050be18 = DAT_14050be18 + 242045.0;
    plVar8 = (longlong *)(param_1 + 0x68);
    if (0xf < *(ulonglong *)(param_1 + 0x80)) {
      plVar8 = (longlong *)*plVar8;
    }
    FUN_140006740("White door missing from map %s",plVar8);
    *param_2 = 0x43480000;
    param_2[1] = 0x43480000;
  }
  else {
    do {
      DAT_14050be14 = DAT_14050be14 + 1;
      plVar4 = plVar9 + 2;
      cVar5 = FUN_14028ec64(*plVar4);
      if (cVar5 == '\0') {
        DAT_14050be14 = DAT_14050be14 + 1;
        plVar10 = plVar4;
        if (param_3[2] == 0) {
          if (DAT_14050be18 < 144.212) {
            DAT_14050be14 = DAT_14050be14 - DAT_14050be10;
          }
          FUN_14028f8e4(plVar9[2],param_2);
          if (0xf < (ulonglong)param_3[3]) {
            FUN_140004184(*param_3,param_3[3] + 1,1);
          }
          param_3[3] = 0xf;
          param_3[2] = 0;
          if (0xf < (ulonglong)param_3[3]) {
            param_3 = (undefined8 *)*param_3;
          }
          *(undefined1 *)param_3 = 0;
          return param_2;
        }
      }
      else if ((((byte)((ushort)*(undefined2 *)(*plVar4 + 8) >> 9) & 1) == 0) &&
              (sVar6 = FUN_140292ca0(*plVar4), sVar6 != 0x692)) {
        if ((param_3[2] == 0) || (*(longlong *)(*plVar4 + 0x28) == 0)) {
LAB_14029afab:
          bVar3 = false;
        }
        else {
          _Buf1 = (undefined8 *)FUN_14029d280(*(undefined8 *)(*plVar4 + 0x28),local_70);
          plVar8 = (longlong *)0x1;
          _Buf2 = param_3;
          if (0xf < (ulonglong)param_3[3]) {
            _Buf2 = (undefined8 *)*param_3;
          }
          puVar1 = _Buf1 + 2;
          if (0xf < (ulonglong)_Buf1[3]) {
            _Buf1 = (undefined8 *)*_Buf1;
          }
          uVar2 = param_3[2];
          _Size = uVar2;
          if (*puVar1 < uVar2) {
            _Size = *puVar1;
          }
          if ((((_Size != 0) && (iVar7 = memcmp(_Buf1,_Buf2,_Size), iVar7 != 0)) ||
              (*puVar1 < uVar2)) || (*puVar1 != uVar2)) goto LAB_14029afab;
          bVar3 = true;
        }
        if ((plVar8 != (longlong *)0x0) && (plVar8 = (longlong *)0x0, 0xf < local_58)) {
          FUN_140004184(local_70[0],local_58 + 1,1);
        }
        plVar10 = local_88;
        plVar4 = local_88;
        if (bVar3) {
          FUN_14028f8e4(plVar9[2],param_2);
          if (0xf < (ulonglong)param_3[3]) {
            FUN_140004184(*param_3,param_3[3] + 1,1);
          }
          param_3[3] = 0xf;
          param_3[2] = 0;
          if (0xf < (ulonglong)param_3[3]) {
            param_3 = (undefined8 *)*param_3;
          }
          *(undefined1 *)param_3 = 0;
          return param_2;
        }
      }
      else {
        plVar4 = local_88;
        if (DAT_14050be18 < 94.4724) {
          DAT_14050be14 = DAT_14050be14 - DAT_14050be10;
        }
      }
      local_88 = plVar4;
      plVar9 = (longlong *)*plVar9;
    } while (plVar9 != (longlong *)*(longlong *)(param_1 + 0xc0));
    if (plVar10 == (longlong *)0x0) goto LAB_14029b0d9;
    FUN_14028f8e4(*plVar10,param_2);
  }
  uVar2 = param_3[3];
joined_r0x00014029b11d:
  if (0xf < uVar2) {
    FUN_140004184(*param_3,uVar2 + 1,1);
  }
  param_3[3] = 0xf;
  param_3[2] = 0;
  if (0xf < (ulonglong)param_3[3]) {
    param_3 = (undefined8 *)*param_3;
  }
  *(undefined1 *)param_3 = 0;
  return param_2;
}
