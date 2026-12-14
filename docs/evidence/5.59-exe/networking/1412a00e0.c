
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1412a00e0(longlong param_1,undefined8 *param_2,ulonglong param_3)

{
  longlong lVar1;
  ulonglong uVar2;
  uint uVar3;
  undefined4 *puVar4;
  ulonglong uVar5;
  undefined1 auStack_a8 [48];
  undefined2 uStack_78;
  ulonglong uStack_48;

  uStack_48 = _DAT_142221bc0 ^ (ulonglong)auStack_a8;
  if (param_3 == 0) {
    param_3 = 1;
  }
  else if (0xff < param_3) {
    param_3 = 0xff;
  }
  uVar5 = *(ulonglong *)(param_1 + 0x28);
  uVar2 = *(longlong *)(param_1 + 0x30) * 0x1c8 + uVar5;
  do {
    if (uVar2 <= uVar5) {
LAB_1412a0152:
      func_0x00014175e520(uStack_48 ^ (ulonglong)auStack_a8);
      return;
    }
    if (*(int *)(uVar5 + 0x38) == 0) {
      lVar1 = func_0x00014129e980(param_3 * 0x50);
      *(longlong *)(uVar5 + 0x40) = lVar1;
      if (lVar1 != 0) {
        *(ulonglong *)(uVar5 + 0x48) = param_3;
        *(undefined4 *)(uVar5 + 0x38) = 1;
        *(undefined8 *)(uVar5 + 0x24) = *param_2;
        *(int *)(param_1 + 0x20) = *(int *)(param_1 + 0x20) + 0x6d2b79f5;
        uVar3 = *(uint *)(param_1 + 0x20);
        uVar3 = (uVar3 >> 0xf ^ uVar3) * (uVar3 | 1);
        uVar3 = (uVar3 >> 7 ^ uVar3) * (uVar3 | 0x3d) + uVar3 ^ uVar3;
        *(uint *)(uVar5 + 0x1c) = uVar3 >> 0xe ^ uVar3;
        *(undefined4 *)(uVar5 + 0xd0) = *(undefined4 *)(param_1 + 0x1c);
        if (*(uint *)(param_1 + 0x14) != 0) {
          uVar3 = (*(uint *)(param_1 + 0x14) >> 0x10) << 0xc;
          *(uint *)(uVar5 + 0xd4) = uVar3;
          if (uVar3 < 0x1000) {
            *(undefined4 *)(uVar5 + 0xd4) = 0x1000;
            goto LAB_1412a0218;
          }
          if (uVar3 < 0x10001) goto LAB_1412a0218;
        }
        *(undefined4 *)(uVar5 + 0xd4) = 0x10000;
LAB_1412a0218:
        puVar4 = *(undefined4 **)(uVar5 + 0x40);
        if (puVar4 < puVar4 + param_3 * 0x14) {
          do {
            *puVar4 = 0;
            *(undefined4 *)((longlong)puVar4 + 0x26) = 0;
            func_0x0001412a0700(puVar4 + 0xc);
            func_0x0001412a0700(puVar4 + 0x10);
            *(undefined2 *)(puVar4 + 1) = 0;
            *(undefined8 *)((longlong)puVar4 + 6) = 0;
            *(undefined8 *)((longlong)puVar4 + 0xe) = 0;
            *(undefined8 *)((longlong)puVar4 + 0x16) = 0;
            *(undefined8 *)((longlong)puVar4 + 0x1e) = 0;
            puVar4 = puVar4 + 0x14;
          } while (puVar4 < (undefined4 *)(*(longlong *)(uVar5 + 0x40) + param_3 * 0x50));
        }
        uStack_78 = 0xff82;
        func_0x000142c5143f(*(undefined2 *)(uVar5 + 0x1a));
        return;
      }
      goto LAB_1412a0152;
    }
    uVar5 = uVar5 + 0x1c8;
  } while( true );
}
