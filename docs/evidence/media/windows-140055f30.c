
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void * FUN_140055f30(longlong param_1,undefined8 *param_2,int *param_3,char param_4,char param_5)

{
  longlong *plVar1;
  char cVar2;
  long lVar3;
  longlong *plVar4;
  void *_DstBuf;
  undefined8 uVar5;
  FILE *_File;
  void *pvVar6;
  undefined8 *puVar7;
  undefined1 auStack_d8 [32];
  int local_b8 [2];
  undefined1 local_b0 [16];
  undefined8 local_a0;
  undefined8 local_98;
  undefined8 local_90;
  undefined8 *local_88;
  undefined1 local_80;
  undefined7 uStack_7f;
  undefined8 local_70;
  ulonglong local_68;
  undefined8 local_60 [3];
  ulonglong local_48;
  ulonglong local_40;

  local_90 = 0xfffffffffffffffe;
  local_40 = DAT_1403fff60 ^ (ulonglong)auStack_d8;
  plVar4 = *(longlong **)(param_1 + 8);
  local_88 = param_2;
  if (plVar4 != (longlong *)*plVar4) {
    do {
      plVar1 = *(longlong **)(plVar4[1] + 0x10);
      local_98 = 0xf;
      local_a0 = 0;
      local_b0[0] = 0;
      FUN_140004d38(local_b0,param_2,0,0xffffffffffffffff);
      _DstBuf = (void *)(**(code **)(*plVar1 + 8))(plVar1,local_b0);
      if (_DstBuf != (void *)0x0) goto LAB_140056126;
      plVar4 = (longlong *)plVar4[1];
    } while (plVar4 != (longlong *)**(undefined8 **)(param_1 + 8));
  }
  if (param_4 != '\0') {
    uVar5 = FUN_14009fa60(local_60);
    uVar5 = FUN_140056bb0(&local_80,uVar5,param_2);
    FID_conflict_operator_(param_2,uVar5);
    if (0xf < local_68) {
      FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
    }
    local_68 = 0xf;
    local_70 = 0;
    local_80 = 0;
    if (0xf < local_48) {
      FUN_140004184(local_60[0],local_48 + 1,1);
    }
  }
  puVar7 = param_2;
  if (0xf < (ulonglong)param_2[3]) {
    puVar7 = (undefined8 *)*param_2;
  }
  _File = (FILE *)FUN_1402d23f0(puVar7,&DAT_14032c470);
  if (_File != (FILE *)0x0) {
    FUN_1402d29b8(_File,0,2);
    lVar3 = common_ftell<long>(_File);
    *param_3 = lVar3;
    FUN_1402d29b8(_File,0,0);
    _DstBuf = operator_new((longlong)(*param_3 + 1));
    if (_DstBuf != (void *)0x0) {
      *(undefined1 *)((longlong)*param_3 + (longlong)_DstBuf) = 0;
      fread(_DstBuf,(longlong)*param_3,1,_File);
      fclose(_File);
LAB_140056126:
      if ((param_5 == '\0') || (cVar2 = FUN_1400928c8(_DstBuf), cVar2 == '\0')) {
        if (0xf < (ulonglong)param_2[3]) {
          FUN_140004184(*param_2,param_2[3] + 1,1);
        }
        param_2[3] = 0xf;
        param_2[2] = 0;
        if (0xf < (ulonglong)param_2[3]) {
          param_2 = (undefined8 *)*param_2;
        }
      }
      else {
        pvVar6 = (void *)FUN_140092d38(_DstBuf,local_b8);
        *param_3 = local_b8[0];
        if (_DstBuf != (void *)0x0) {
          FUN_1402c8cd4(_DstBuf);
        }
        if (0xf < (ulonglong)param_2[3]) {
          FUN_140004184(*param_2,param_2[3] + 1,1);
        }
        param_2[3] = 0xf;
        param_2[2] = 0;
        _DstBuf = pvVar6;
        if (0xf < (ulonglong)param_2[3]) {
          param_2 = (undefined8 *)*param_2;
        }
      }
      goto LAB_1400561bf;
    }
    puVar7 = param_2;
    if (0xf < (ulonglong)param_2[3]) {
      puVar7 = (undefined8 *)*param_2;
    }
    FUN_140006740("Out of memory opening %s?",puVar7);
  }
  if (0xf < (ulonglong)param_2[3]) {
    FUN_140004184(*param_2,param_2[3] + 1,1);
  }
  param_2[3] = 0xf;
  param_2[2] = 0;
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  _DstBuf = (void *)0x0;
LAB_1400561bf:
  *(undefined1 *)param_2 = 0;
  return _DstBuf;
}
