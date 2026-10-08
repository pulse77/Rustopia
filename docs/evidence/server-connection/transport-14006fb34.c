
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_14006fb34(longlong param_1,undefined4 *param_2,ulonglong param_3,u_long param_4)

{
  undefined4 uVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  longlong lVar4;
  ulonglong uVar5;
  ulonglong uVar6;
  undefined4 *puVar7;
  longlong lVar8;
  undefined1 auStack_a8 [32];
  undefined2 local_88;
  undefined2 local_78 [2];
  u_short local_74;
  undefined1 local_72;
  undefined1 local_71;
  u_long local_70;
  u_long local_6c;
  u_long local_68;
  u_long local_64;
  u_long local_60;
  u_long local_5c;
  u_long local_58;
  u_long local_54;
  undefined4 local_50;
  u_long local_4c;
  ulonglong local_48;

  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  if (param_3 == 0) {
    param_3 = 1;
  }
  else if (0xff < param_3) {
    param_3 = 0xff;
  }
  uVar6 = *(ulonglong *)(param_1 + 0x40);
  uVar5 = *(longlong *)(param_1 + 0x48) * 0x1e8 + uVar6;
  for (; (uVar6 < uVar5 && (*(int *)(uVar6 + 0x48) != 0)); uVar6 = uVar6 + 0x1e8) {
  }
  if (uVar6 < uVar5) {
    lVar8 = param_3 * 0x50;
    lVar4 = FUN_14006e66c(lVar8);
    *(longlong *)(uVar6 + 0x50) = lVar4;
    if (lVar4 != 0) {
      *(ulonglong *)(uVar6 + 0x58) = param_3;
      *(undefined4 *)(uVar6 + 0x48) = 1;
      uVar1 = param_2[1];
      uVar2 = param_2[2];
      uVar3 = param_2[3];
      *(undefined4 *)(uVar6 + 0x24) = *param_2;
      *(undefined4 *)(uVar6 + 0x28) = uVar1;
      *(undefined4 *)(uVar6 + 0x2c) = uVar2;
      *(undefined4 *)(uVar6 + 0x30) = uVar3;
      *(undefined8 *)(uVar6 + 0x34) = *(undefined8 *)(param_2 + 4);
      *(int *)(param_1 + 0x38) = *(int *)(param_1 + 0x38) + 1;
      *(undefined4 *)(uVar6 + 0x1c) = *(undefined4 *)(param_1 + 0x38);
      if (*(uint *)(param_1 + 0x2c) == 0) {
        *(undefined4 *)(uVar6 + 0xe4) = 0x10000;
      }
      else {
        *(uint *)(uVar6 + 0xe4) = (*(uint *)(param_1 + 0x2c) >> 0x10) << 0xc;
      }
      if (*(uint *)(uVar6 + 0xe4) < 0x1000) {
        *(undefined4 *)(uVar6 + 0xe4) = 0x1000;
      }
      else if (0x10000 < *(uint *)(uVar6 + 0xe4)) {
        *(undefined4 *)(uVar6 + 0xe4) = 0x10000;
      }
      uVar5 = *(ulonglong *)(uVar6 + 0x50);
      if (uVar5 < uVar5 + lVar8) {
        puVar7 = (undefined4 *)(uVar5 + 0x26);
        do {
          *(undefined4 *)((longlong)puVar7 + -0x26) = 0;
          *puVar7 = 0;
          FUN_1400702d4((longlong)puVar7 + 10);
          FUN_1400702d4((longlong)puVar7 + 0x1a);
          *(undefined2 *)((longlong)puVar7 + -0x22) = 0;
          FUN_1402cbb80(puVar7 + -8,0,0x20);
          uVar5 = (longlong)puVar7 + 0x2a;
          puVar7 = puVar7 + 0x14;
        } while (uVar5 < (ulonglong)(*(longlong *)(uVar6 + 0x50) + lVar8));
      }
      local_78[0] = 0xff82;
      local_74 = htons(*(u_short *)(uVar6 + 0x1a));
      local_72 = *(undefined1 *)(uVar6 + 0x21);
      local_71 = *(undefined1 *)(uVar6 + 0x20);
      local_70 = htonl(*(u_long *)(uVar6 + 0xe0));
      local_6c = htonl(*(u_long *)(uVar6 + 0xe4));
      local_68 = htonl((u_long)param_3);
      local_64 = htonl(*(u_long *)(param_1 + 0x28));
      local_60 = htonl(*(u_long *)(param_1 + 0x2c));
      local_5c = htonl(*(u_long *)(uVar6 + 0xb4));
      local_58 = htonl(*(u_long *)(uVar6 + 0xac));
      local_54 = htonl(*(u_long *)(uVar6 + 0xb0));
      local_50 = *(undefined4 *)(uVar6 + 0x1c);
      local_4c = htonl(param_4);
      local_88 = 0;
      FUN_140070f30(uVar6,local_78,0,0);
      return uVar6;
    }
  }
  return 0;
}
