
/* WARNING: Control flow encountered bad instruction data */

undefined8 FUN_1412a1a90(longlong param_1,byte param_2,longlong *param_3)

{
  ushort uVar1;
  undefined1 auVar2 [16];
  undefined1 auVar3 [16];
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined8 uVar11;
  undefined2 uVar12;
  uint uVar13;
  undefined4 uVar14;
  undefined1 *puVar15;
  undefined8 uVar16;
  longlong lVar17;
  undefined2 uVar18;
  undefined1 **ppuVar19;
  longlong lVar20;
  undefined1 *puVar21;
  ushort *puVar22;
  undefined1 uVar23;
  undefined4 uStackX_18;
  undefined1 *puStack_a0;
  undefined1 auStack_98 [24];
  undefined8 **appuStack_80 [2];
  undefined2 uStack_6a;
  undefined1 uStack_68;
  byte bStack_67;
  undefined2 uStack_64;

  ppuVar19 = (undefined1 **)auStack_98;
  if ((*(int *)(param_1 + 0x38) == 5) && ((ulonglong)param_2 < *(ulonglong *)(param_1 + 0x48))) {
    puVar15 = (undefined1 *)param_3[3];
    if (puVar15 <= *(undefined1 **)(*(longlong *)(param_1 + 0x10) + 0x2b00)) {
      lVar20 = -0x26;
      puVar22 = (ushort *)((ulonglong)param_2 * 0x50 + *(longlong *)(param_1 + 0x40));
      if (*(longlong *)(*(longlong *)(param_1 + 0x10) + 0xa90) == 0) {
        lVar20 = -0x22;
      }
      puVar21 = (undefined1 *)(lVar20 + (ulonglong)*(uint *)(param_1 + 0xd0));
      if (puVar21 < puVar15) {
        auVar2._8_8_ = 0;
        auVar2._0_8_ = puVar21;
        auVar3._8_8_ = 0;
        auVar3._0_8_ = puVar15 + -1 + (longlong)puVar21;
        puStack_a0 = SUB168(auVar3 / auVar2,0);
        uVar18 = (undefined2)((ulonglong)(puVar15 + -1 + (longlong)puVar21) % (ulonglong)puVar21);
        if (SUB164(auVar3 / auVar2,0) < 0x100001) {
          if ((((byte)(int)param_3[1] & 9) == 8) && (uVar1 = puVar22[1], uVar1 < 0xffff)) {
            uVar23 = 0xc;
          }
          else {
            uVar1 = *puVar22;
            uVar23 = 0x88;
          }
          uVar12 = func_0x000142be7edc(uVar1 + 1);
          func_0x0001412a0700(appuStack_80);
          puVar15 = (undefined1 *)param_3[3];
          if (puVar15 == (undefined1 *)0x0) {
            *param_3 = *param_3;
            if ((undefined8 ***)appuStack_80[0] != appuStack_80) {
              do {
                uVar16 = func_0x0001412a0760(appuStack_80[0]);
                func_0x0001412a1d80(param_1,uVar16);
              } while ((undefined8 ***)appuStack_80[0] != appuStack_80);
            }
            return 0;
          }
          if (puVar21 <= puVar15) {
            puVar15 = puVar21;
          }
          lVar20 = func_0x00014129e980(0x60);
          if (lVar20 != 0) {
            *(undefined4 *)(lVar20 + 0x20) = 0;
            *(short *)(lVar20 + 0x24) = (short)puVar15;
            *(longlong **)(lVar20 + 0x58) = param_3;
            *(undefined1 *)(lVar20 + 0x28) = uVar23;
            *(byte *)(lVar20 + 0x29) = param_2;
            *(undefined2 *)(lVar20 + 0x2c) = uVar12;
            uVar13 = func_0x00014268f0ae((ulonglong)puVar15 & 0xffff);
            *(short *)(lVar20 + 0x2e) = (short)param_3;
            uVar14 = func_0x000142bd5325(uStackX_18);
            *(undefined4 *)(lVar20 + 0x30) = uVar14;
            uVar14 = func_0x000142c134e5(0);
            uVar23 = in(uVar18);
            *puVar15 = uVar23;
            *(undefined4 *)(lVar20 + 0x34) = uVar14;
            func_0x000142bd3b21(*(undefined4 *)((ulonglong)uVar13 + 0x18));
                    /* WARNING: Bad instruction - Truncating control flow here */
            halt_baddata();
          }
          if ((undefined8 ***)appuStack_80[0] != appuStack_80) {
            do {
              uVar16 = func_0x0001412a0760(appuStack_80[0]);
              func_0x00014129e910(uVar16);
            } while ((undefined8 ***)appuStack_80[0] != appuStack_80);
          }
        }
      }
      else {
        bStack_67 = param_2;
        if (((byte)*(uint *)(param_3 + 1) & 3) == 2) {
          uStack_68 = 0x49;
          ppuVar19 = &puStack_a0;
          puStack_a0 = puVar21;
          uStack_6a = func_0x000142c70af0((ulonglong)puVar15 & 0xffff);
        }
        else {
          if (((*(uint *)(param_3 + 1) & 1) == 0) && (puVar22[1] != 0xffff)) {
            uStack_68 = 7;
            puStack_a0 = &UNK_1412a1d05;
            func_0x000142bed6cd((ulonglong)puVar15 & 0xffff);
                    /* WARNING: Bad instruction - Truncating control flow here */
            halt_baddata();
          }
          uStack_68 = 0x86;
          puStack_a0 = (undefined1 *)0x1412a1d1a;
          uStack_64 = func_0x000142bb2940((ulonglong)puVar15 & 0xffff);
        }
        lVar20 = param_3[3];
        *(undefined8 *)((longlong)ppuVar19 + -8) = 0x1412a1d2e;
        lVar17 = func_0x00014129e980(0x60);
        if (lVar17 != 0) {
          uVar16 = *(undefined8 *)((longlong)ppuVar19 + 0x30);
          uVar11 = *(undefined8 *)((longlong)ppuVar19 + 0x38);
          *(short *)(lVar17 + 0x24) = (short)lVar20;
          uVar14 = *(undefined4 *)((longlong)ppuVar19 + 0x40);
          uVar4 = *(undefined4 *)((longlong)ppuVar19 + 0x44);
          uVar5 = *(undefined4 *)((longlong)ppuVar19 + 0x48);
          uVar6 = *(undefined4 *)((longlong)ppuVar19 + 0x4c);
          *(undefined4 *)(lVar17 + 0x20) = 0;
          *(undefined8 *)(lVar17 + 0x28) = uVar16;
          *(undefined8 *)(lVar17 + 0x30) = uVar11;
          *(longlong **)(lVar17 + 0x58) = param_3;
          uVar7 = *(undefined4 *)((longlong)ppuVar19 + 0x50);
          uVar8 = *(undefined4 *)((longlong)ppuVar19 + 0x54);
          uVar9 = *(undefined4 *)((longlong)ppuVar19 + 0x58);
          uVar10 = *(undefined4 *)((longlong)ppuVar19 + 0x5c);
          *(undefined4 *)(lVar17 + 0x38) = uVar14;
          *(undefined4 *)(lVar17 + 0x3c) = uVar4;
          *(undefined4 *)(lVar17 + 0x40) = uVar5;
          *(undefined4 *)(lVar17 + 0x44) = uVar6;
          *(undefined4 *)(lVar17 + 0x48) = uVar7;
          *(undefined4 *)(lVar17 + 0x4c) = uVar8;
          *(undefined4 *)(lVar17 + 0x50) = uVar9;
          *(undefined4 *)(lVar17 + 0x54) = uVar10;
          *param_3 = *param_3 + 1;
          *(undefined8 *)((longlong)ppuVar19 + -8) = 0x1412a1d6f;
          func_0x0001412a1d80(param_1,lVar17);
          return 0;
        }
      }
    }
  }
  return 0xffffffff;
}
