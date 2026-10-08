
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1401c5778(longlong param_1)

{
  char cVar1;
  uint uVar2;
  int iVar3;
  undefined4 uVar4;
  ulonglong uVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined1 auStack_a8 [32];
  undefined8 local_88;
  undefined4 local_80;
  int local_78 [2];
  longlong local_70;
  undefined8 local_60;
  undefined8 local_58;
  undefined1 local_50;
  undefined7 uStack_4f;
  undefined8 local_40;
  ulonglong local_38;
  ulonglong local_30;

  local_58 = 0xfffffffffffffffe;
  uVar5 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  if (*(longlong *)(param_1 + 0xe0) != 0) {
    local_30 = uVar5;
    if ((*(int *)(param_1 + 0xfc) == 0) ||
       (uVar2 = FUN_140008a88(0), uVar2 <= *(uint *)(param_1 + 0xfc))) {
      if ((*(int *)(param_1 + 0xf0) != 0) &&
         (uVar2 = FUN_140008a88(0), *(uint *)(param_1 + 0xf0) < uVar2)) {
        FUN_140006740("Connection timed out");
        FUN_14020a070("`4Error connecting!`` Timed out. Click `5Cancel`` to try again. If you have a valid internet connection, the server might be down or rebooting, check `5@growtopiagame`` on twitter for more information. Trying again in `w%d`` seconds."
                      ,0x1e);
        *(undefined4 *)(param_1 + 0xf8) = 4;
        *(undefined4 *)(param_1 + 0xf0) = 0;
        *(undefined4 *)(param_1 + 0x150) = 0;
        DAT_14040b42c = DAT_14040b42c + 1;
        FUN_140070964(*(undefined8 *)(param_1 + 0xe8));
        DAT_14040b430 = DAT_14040b430 + 206048.0;
        *(undefined1 *)(param_1 + 0x125) = 0;
        local_38 = 0xf;
        local_40 = 0;
        local_50 = 0;
        FUN_140004e60(&local_50,"OnReconnect",0xb);
        uVar4 = FUN_1400068b8();
        uVar6 = FUN_1400a6e70();
        uVar7 = FUN_1400a2098();
        local_88 = 0;
        local_80 = uVar4;
        FUN_140067acc(uVar7,uVar6,30000,&local_50);
        if (0xf < local_38) {
          FUN_140004184(CONCAT71(uStack_4f,local_50),local_38 + 1,1);
        }
      }
      uVar2 = *(int *)(param_1 + 0xf8) - 3;
      uVar5 = (ulonglong)uVar2;
      if ((1 < uVar2) && (*(int *)(param_1 + 0xf8) != 0)) {
        uVar5 = FUN_140071750(*(undefined8 *)(param_1 + 0xe0),local_78,0);
        iVar3 = (int)uVar5;
        while (0 < iVar3) {
          if (DAT_14040b430 < 37.8642) {
            DAT_14040b42c = DAT_14040b42c - DAT_14040b428;
          }
          if (local_78[0] == 1) {
            FUN_1400999a8("Connection succeeded.");
            *(undefined4 *)(param_1 + 0xf8) = 2;
            *(undefined **)(local_70 + 0x40) = &DAT_14034e928;
            *(undefined4 *)(param_1 + 0xf0) = 0;
          }
          else if (local_78[0] == 2) {
            if (*(char *)(param_1 + 0x125) != '\0') {
              if ((*(int *)(param_1 + 0xf8) != 5) && (0 < *(int *)(param_1 + 0x150))) {
                lVar8 = FUN_1400a6e18();
                FUN_1401c0150(*(undefined8 *)(lVar8 + 0xb18),*(undefined4 *)(param_1 + 0xf4));
              }
              cVar1 = FUN_140224c70();
              uVar6 = 2000;
              if (cVar1 != '\0') {
                uVar6 = 15000;
              }
              FUN_1401c8860(param_1,0,uVar6);
            }
            *(undefined8 *)(local_70 + 0x40) = 0;
            *(undefined4 *)(param_1 + 0xf8) = 3;
            DAT_14040b42c = DAT_14040b42c + 1;
          }
          else if (local_78[0] == 3) {
            if (*(int *)(param_1 + 0xf8) != 5) {
              FUN_1401c5c08(param_1,local_78);
              DAT_14040b42c = DAT_14040b42c + 0x2c;
            }
            FUN_140070418(local_60);
          }
          uVar5 = FUN_140071750(*(undefined8 *)(param_1 + 0xe0),local_78,0);
          iVar3 = (int)uVar5;
        }
      }
    }
    else {
      if (*(longlong *)(param_1 + 0xe8) != 0) {
        FUN_140070a7c(*(longlong *)(param_1 + 0xe8),0);
        *(undefined8 *)(param_1 + 0xe8) = 0;
      }
      FUN_14006fa9c(*(undefined8 *)(param_1 + 0xe0));
      iVar3 = FUN_1402d3d58();
      uVar5 = (longlong)iVar3 * 0x51eb851f & 0xffffffff;
      if (iVar3 % 100 == 0x51) {
        uVar5 = (ulonglong)(uint)(int)DAT_14040b428;
        DAT_14040b430 = DAT_14040b430 + (float)(int)DAT_14040b428;
      }
      *(undefined8 *)(param_1 + 0xe0) = 0;
      *(undefined8 *)(param_1 + 0xf8) = 0;
      *(undefined1 *)(param_1 + 0x125) = 0;
      *(undefined4 *)(param_1 + 0x150) = 0;
    }
  }
  return uVar5;
}
