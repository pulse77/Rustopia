/* WARNING: Removing unreachable block (ram,0x0093f460) */
/* WARNING: Removing unreachable block (ram,0x0093f318) */
/* WARNING: Removing unreachable block (ram,0x0093f2f8) */
/* WARNING: Removing unreachable block (ram,0x0093f440) */
/* WARNING: Removing unreachable block (ram,0x0093f480) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetSilkWormString(int, World*) */

void Tile::GetSilkWormString(int param_1,World *param_2)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  uint uVar5;
  ulong uVar6;
  long *plVar7;
  undefined8 *puVar8;
  ulong uVar9;
  undefined8 *in_x8;
  int *piVar10;
  long local_90;
  long local_88;
  long local_80;
  long local_78;
  long local_70;
  undefined8 local_68 [4];
  long local_48;

  lVar3 = ___stack_chk_guard;
  uVar6 = (ulong)(uint)param_1;
                    /* catch() { ... } // from try @ 0093ea18 with catch @ 0093efb4 */
  local_48 = ___stack_chk_guard;
  if (*(short *)(uVar6 + 4) == 0) {
                    /* catch() { ... } // from try @ 0093ebc8 with catch @ 0093f094 */
    FUN_010edbf8();
  }
  else if (*(long *)(uVar6 + 0x28) == 0) {
    FUN_010edbf8();
  }
  else {
    FUN_010f1568(&local_78,*(long *)(uVar6 + 0x28) + 0x10);
                    /* catch() { ... } // from try @ 0093ea74 with catch @ 0093efec */
    plVar7 = (long *)FUN_010f03d0(&local_78,0,&DAT_0111e2d3,2);
    local_70 = *plVar7;
    *plVar7 = (long)&DAT_016128e8;
                    /* catch() { ... } // from try @ 0093eaf8 with catch @ 0093f024 */
    puVar8 = (undefined8 *)FUN_010ee814(&local_70," the Silkworm``",0xf);
    local_68[0] = *puVar8;
    *puVar8 = &DAT_016128e8;
    if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
      piVar10 = (int *)(local_70 + -8);
      do {
        iVar4 = *piVar10;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
        if (bVar2) {
          *piVar10 = iVar4 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar4 < 1) {
                    /* catch() { ... } // from try @ 0093f344 with catch @ 0093f30c */
        operator_delete((undefined8 *)(local_70 + -0x18));
      }
    }
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
      piVar10 = (int *)(local_78 + -8);
      do {
        iVar4 = *piVar10;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
        if (bVar2) {
          *piVar10 = iVar4 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar4 < 1) {
                    /* try { // try from 0093f32c to 00a3f343 has its CatchHandler @ 0093f35c */
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
                    /* catch() { ... } // from try @ 0093eb68 with catch @ 0093f05c */
    if (((byte)(*(TileExtra **)(uVar6 + 0x28))[9] & 1) == 0) {
      iVar4 = TileExtra::GetTamagotchiSick(*(TileExtra **)(uVar6 + 0x28));
      if (iVar4 == 0) {
        uVar9 = TileExtra::GetTamagotchiFood(*(TileExtra **)(uVar6 + 0x28));
        if (((uint)(uVar9 >> 6) & 0x3ffffff) < 0x2a3) {
          FUN_010ee814(local_68,"\n`5Hungry!``",0xc);
        }
        else {
                    /* catch() { ... } // from try @ 0093f1a0 with catch @ 0093f240 */
          uVar9 = TileExtra::GetTamagotchiWater(*(TileExtra **)(uVar6 + 0x28));
                    /* catch() { ... } // from try @ 0093f1b4 with catch @ 0093f248 */
          if (((uint)(uVar9 >> 6) & 0x3ffffff) < 0x2a3) {
            FUN_010ee814(local_68,"\n`1Thirsty!``",0xd);
          }
          else {
                    /* try { // try from 0093f2d0 to 00a3f2e7 has its CatchHandler @ 0093f2f8 */
            uVar9 = TileExtra::GetTamagotchiFood(*(TileExtra **)(uVar6 + 0x28));
            if (((uint)(uVar9 >> 7) & 0x1ffffff) < 0x7e9) {
                    /* try { // try from 0093f3a4 to 00a3f3b7 has its CatchHandler @ 0093f5bc */
              uVar5 = TileExtra::GetTamagotchiWater(*(TileExtra **)(uVar6 + 0x28));
              if (0x3f47f < uVar5) {
                    /* try { // try from 0093f3bc to 00a3f403 has its CatchHandler @ 0093f568 */
                FUN_010ee814(local_68,"\n`1Bloated!``",0xd);
              }
            }
            else {
                    /* try { // try from 0093f2e8 to 00a3f30b has its CatchHandler @ 0093f2b0 */
              FUN_010ee814(local_68,"\n`5Stuffed full!``",0x12);
            }
          }
        }
      }
      else {
        FUN_010ee814(local_68,"\n`2Feeling ill.``",0x11);
      }
      if (0x1517f < *(int *)(*(long *)(uVar6 + 0x28) + 0x34)) {
        FUN_010ee814(local_68,"\n`9(Punch to collect silk)``",0x1c);
      }
    }
    else {
      FUN_010ee814(local_68,"\n`7R.I.P.``",0xb);
                    /* catch() { ... } // from try @ 0093e9a0 with catch @ 0093f0e0 */
      uVar5 = TileExtra::GetGrowth(*(TileExtra **)(uVar6 + 0x28));
                    /* catch() { ... } // from try @ 0093ea04 with catch @ 0093f0e8 */
                    /* catch() { ... } // from try @ 0093ea60 with catch @ 0093f0f0 */
      toString<unsigned_int>(uVar5 / 0x15180);
                    /* catch() { ... } // from try @ 0093eac8 with catch @ 0093f0f8 */
                    /* catch() { ... } // from try @ 0093eae0 with catch @ 0093f104 */
                    /* catch() { ... } // from try @ 0093ec14 with catch @ 0093f10c */
      plVar7 = (long *)FUN_010f03d0(&local_90,0,"\n`7Died at ",0xb);
      local_88 = *plVar7;
                    /* catch() { ... } // from try @ 0093ec44 with catch @ 0093f114 */
                    /* catch() { ... } // from try @ 0093eca0 with catch @ 0093f11c */
      *plVar7 = (long)&DAT_016128e8;
                    /* catch() { ... } // from try @ 0093eb50 with catch @ 0093f128 */
                    /* catch() { ... } // from try @ 0093ebb4 with catch @ 0093f130 */
      plVar7 = (long *)FUN_010ee814(&local_88," days of ",9);
      local_80 = *plVar7;
                    /* catch() { ... } // from try @ 0093ec6c with catch @ 0093f138 */
      *plVar7 = (long)&DAT_016128e8;
                    /* catch() { ... } // from try @ 0093ec7c with catch @ 0093f140 */
      FUN_010ee654(local_68,&local_80);
      if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
        piVar10 = (int *)(local_80 + -8);
                    /* try { // try from 0093f344 to 00a3f36f has its CatchHandler @ 0093f30c */
        do {
          iVar4 = *piVar10;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
          if (bVar2) {
            *piVar10 = iVar4 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar4 < 1) {
          operator_delete((undefined8 *)(local_80 + -0x18));
        }
      }
      if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 0093f32c with catch @ 0093f35c */
        piVar10 = (int *)(local_88 + -8);
        do {
          iVar4 = *piVar10;
                    /* catch() { ... } // from try @ 0093f470 with catch @ 0093f370 */
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
          if (bVar2) {
            *piVar10 = iVar4 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
                    /* try { // try from 0093f470 to 00a3f5df has its CatchHandler @ 0093f370 */
        if (iVar4 < 1) {
          operator_delete((undefined8 *)(local_88 + -0x18));
        }
      }
                    /* catch() { ... } // from try @ 0093f1c4 with catch @ 0093f174 */
      if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
        piVar10 = (int *)(local_90 + -8);
        do {
          iVar4 = *piVar10;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar10,0x10);
          if (bVar2) {
            *piVar10 = iVar4 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar4 < 1) {
          operator_delete((undefined8 *)(local_90 + -0x18));
        }
      }
      uVar9 = TileExtra::GetGrowth(*(TileExtra **)(uVar6 + 0x28));
      if (((uint)(uVar9 >> 9) & 0x7fffff) < 0xd2f) {
        iVar4 = TileExtra::GetTamagotchiFood(*(TileExtra **)(uVar6 + 0x28));
                    /* try { // try from 0093f1b4 to 00a3f1c3 has its CatchHandler @ 0093f248 */
        if ((iVar4 == 0) ||
           (iVar4 = TileExtra::GetTamagotchiWater(*(TileExtra **)(uVar6 + 0x28)), iVar4 == 0)) {
          iVar4 = TileExtra::GetTamagotchiWater(*(TileExtra **)(uVar6 + 0x28));
          if ((iVar4 == 0) &&
             (iVar4 = TileExtra::GetTamagotchiFood(*(TileExtra **)(uVar6 + 0x28)), iVar4 == 0)) {
                    /* try { // try from 0093f428 to 00a3f43b has its CatchHandler @ 0093f5c4 */
            FUN_010ee814(local_68,"neglect.``",10);
          }
          else {
            iVar4 = TileExtra::GetTamagotchiWater(*(TileExtra **)(uVar6 + 0x28));
            if (iVar4 == 0) {
              FUN_010ee814(local_68,"thirst.``",9);
            }
            else {
              FUN_010ee814(local_68,"starvation.``",0xd);
            }
          }
        }
        else {
                    /* try { // try from 0093f1c4 to 00a3f2af has its CatchHandler @ 0093f174 */
          FUN_010ee814(local_68,"illness.``",10);
        }
      }
      else {
                    /* try { // try from 0093f1a0 to 00a3f1b3 has its CatchHandler @ 0093f240 */
        FUN_010ee814(local_68,"old age.``",10);
      }
    }
    *in_x8 = local_68[0];
  }
  if (lVar3 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
