
/* WARNING: Removing unreachable block (ram,0x00a50094) */
/* WARNING: Removing unreachable block (ram,0x00a4fdc4) */
/* WARNING: Removing unreachable block (ram,0x00a4fd84) */
/* WARNING: Removing unreachable block (ram,0x00a4fda4) */
/* WARNING: Removing unreachable block (ram,0x00a4fde4) */
/* WARNING: Removing unreachable block (ram,0x00a4fe20) */
/* WARNING: Removing unreachable block (ram,0x00a500b4) */
/* WARNING: Removing unreachable block (ram,0x00a500fc) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ApplyWorldSelectData(char const*) */

void ApplyWorldSelectData(char *param_1)

{
  char cVar1;
  bool bVar2;
  long *plVar3;
  long *plVar4;
  long *plVar5;
  int iVar6;
  int iVar7;
  Entity *pEVar8;
  Entity *pEVar9;
  App *this;
  string *psVar10;
  ulong uVar11;
  undefined8 *puVar12;
  int *piVar13;
  float fVar14;
  double dVar15;
  float fVar16;
  long local_190;
  long local_188;
  float local_180;
  float local_17c;
  float fStack_178;
  undefined4 local_174;
  long local_170;
  float local_168;
  float local_164;
  float fStack_160;
  undefined4 local_15c;
  undefined1 auStack_158 [8];
  long local_150;
  undefined1 auStack_148 [8];
  long local_140;
  long *local_138;
  long *plStack_130;
  float local_120;
  float local_11c [2];
  undefined4 local_114;
  undefined1 auStack_110 [8];
  long local_108;
  float local_fc;
  undefined1 auStack_f8 [8];
  long local_f0;
  float local_e4;
  undefined1 auStack_e0 [8];
  long local_d8;
  float local_d0;
  float local_c8;
  undefined1 auStack_c0 [8];
  long local_b8 [2];
  long local_a8;
  long lStack_a0;
  long local_88;

  local_88 = ___stack_chk_guard;
  pEVar8 = (Entity *)GetEntityRoot();
  FUN_010edbf8(local_b8,"WorldSelectMenu",auStack_c0);
  pEVar8 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)local_b8);
  if ((undefined8 *)(local_b8[0] + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_b8[0] + -8);
    do {
      iVar6 = *piVar13;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar2) {
        *piVar13 = iVar6 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_b8[0] + -0x18));
    }
  }
  KillAllOldWords(pEVar8);
  TextScanner::TextScanner((TextScanner *)&local_a8,param_1);
  iPadMap(25.0,0.0);
  GetScreenSize();
  FUN_010edbf8(&local_d8,"name_input_box",auStack_e0);
  pEVar9 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_d8);
  GetPos2DEntity(pEVar9);
  if ((undefined8 *)(local_d8 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_d8 + -8);
    do {
      iVar6 = *piVar13;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar2) {
        *piVar13 = iVar6 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_d8 + -0x18));
    }
  }
  FUN_010edbf8(&local_f0,"name_input_box",auStack_f8);
  pEVar9 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_f0);
  GetSize2DEntity(pEVar9);
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_f0 + -8);
    do {
      iVar6 = *piVar13;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar2) {
        *piVar13 = iVar6 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  FUN_010edbf8(&local_108,"Back",auStack_110);
  pEVar9 = (Entity *)Entity::GetEntityByName(pEVar8,(string *)&local_108);
  GetPos2DEntity(pEVar9);
  fVar16 = local_e4 + local_fc * 1.7;
  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_108 + -8);
    do {
      iVar6 = *piVar13;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar2) {
        *piVar13 = iVar6 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_108 + -0x18));
    }
  }
  local_11c[0] = local_c8;
  local_120 = fVar16;
  iVar6 = GetScreenSizeY();
  fVar14 = 1.8;
  if (iVar6 < 0x5a0) {
    fVar14 = 1.0;
  }
  if (0 < (int)((ulong)(lStack_a0 - local_a8) >> 3)) {
    iVar6 = 0;
    do {
      FUN_010edbf8(&local_140,&DAT_01125369,auStack_148);
      TextScanner::TokenizeLine((TextScanner *)&local_a8,iVar6,(string *)&local_140);
      if ((undefined8 *)(local_140 + -0x18) != &DAT_016128d0) {
        piVar13 = (int *)(local_140 + -8);
        do {
          iVar7 = *piVar13;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
          if (bVar2) {
            *piVar13 = iVar7 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar7 < 1) {
          operator_delete((undefined8 *)(local_140 + -0x18));
        }
      }
      plVar3 = local_138;
      plVar4 = plStack_130;
      if (local_138 != plStack_130) {
        iVar7 = FUN_010efa20(local_138,"default");
        if (iVar7 == 0) {
          this = (App *)GetApp();
          FUN_010edbf8(&local_150,"lastworld",auStack_158);
          psVar10 = (string *)App::GetVar(this,(string *)&local_150);
          Variant::Set(psVar10);
          puVar12 = (undefined8 *)(local_150 + -0x18);
          plVar3 = local_138;
          plVar4 = plStack_130;
          if (puVar12 != &DAT_016128d0) {
            piVar13 = (int *)(local_150 + -8);
            do {
              iVar7 = *piVar13;
              cVar1 = '\x01';
              bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
              if (bVar2) {
                *piVar13 = iVar7 + -1;
                cVar1 = ExclusiveMonitorsStatus();
              }
            } while (cVar1 != '\0');
LAB_00a500c0:
            plVar3 = local_138;
            plVar4 = plStack_130;
            if (iVar7 < 1) {
              operator_delete(puVar12);
              plVar3 = local_138;
              plVar4 = plStack_130;
            }
          }
        }
        else {
          iVar7 = FUN_010efa20(local_138,"add_floater");
          if (iVar7 == 0) {
            local_168 = local_c8;
            local_15c = local_114;
            local_164 = fVar16;
            fStack_160 = local_c8 + local_d0;
            FUN_010f1568(&local_170,local_138 + 1);
            plVar3 = local_138;
            iVar7 = atoi((char *)local_138[2]);
            dVar15 = atof((char *)plVar3[3]);
            uVar11 = strtoul((char *)plVar3[4],(char **)0x0,0);
            AddFloater(fVar14 * (float)dVar15,uVar11,pEVar8,local_11c,&local_120,&local_168,
                       &local_170,iVar7,uVar11 & 0xffffffff);
            puVar12 = (undefined8 *)(local_170 + -0x18);
            plVar3 = local_138;
            plVar4 = plStack_130;
            if (puVar12 != &DAT_016128d0) {
              piVar13 = (int *)(local_170 + -8);
              do {
                iVar7 = *piVar13;
                cVar1 = '\x01';
                bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
                if (bVar2) {
                  *piVar13 = iVar7 + -1;
                  cVar1 = ExclusiveMonitorsStatus();
                }
              } while (cVar1 != '\0');
              goto LAB_00a500c0;
            }
          }
          else {
            iVar7 = FUN_010efa20(local_138,"add_button");
            if (iVar7 == 0) {
              local_180 = local_c8;
              local_174 = local_114;
              local_17c = fVar16;
              fStack_178 = local_c8 + local_d0;
              FUN_010f1568(&local_188,local_138 + 1);
              FUN_010f1568(&local_190,local_138 + 2);
              plVar3 = local_138;
              dVar15 = atof((char *)local_138[3]);
              uVar11 = strtoul((char *)plVar3[4],(char **)0x0,0);
              AddFloaterButton(fVar14 * (float)dVar15,uVar11,pEVar8,local_11c,&local_120,&local_180,
                               &local_188,&local_190,uVar11 & 0xffffffff);
              if ((undefined8 *)(local_190 + -0x18) != &DAT_016128d0) {
                piVar13 = (int *)(local_190 + -8);
                do {
                  iVar7 = *piVar13;
                  cVar1 = '\x01';
                  bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
                  if (bVar2) {
                    *piVar13 = iVar7 + -1;
                    cVar1 = ExclusiveMonitorsStatus();
                  }
                } while (cVar1 != '\0');
                if (iVar7 < 1) {
                  operator_delete((undefined8 *)(local_190 + -0x18));
                }
              }
              puVar12 = (undefined8 *)(local_188 + -0x18);
              plVar3 = local_138;
              plVar4 = plStack_130;
              if (puVar12 != &DAT_016128d0) {
                piVar13 = (int *)(local_188 + -8);
                do {
                  iVar7 = *piVar13;
                  cVar1 = '\x01';
                  bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
                  if (bVar2) {
                    *piVar13 = iVar7 + -1;
                    cVar1 = ExclusiveMonitorsStatus();
                  }
                } while (cVar1 != '\0');
                goto LAB_00a500c0;
              }
            }
            else {
              FUN_010efa20(local_138,"setup_simple_menu");
              plVar3 = local_138;
              plVar4 = plStack_130;
            }
          }
        }
      }
      for (; plVar5 = plStack_130, plVar3 != plStack_130; plVar3 = plVar3 + 1) {
        puVar12 = (undefined8 *)(*plVar3 + -0x18);
        plStack_130 = plVar4;
        if (puVar12 != &DAT_016128d0) {
          piVar13 = (int *)(*plVar3 + -8);
          do {
            iVar7 = *piVar13;
            cVar1 = '\x01';
            bVar2 = (bool)ExclusiveMonitorPass(piVar13,0x10);
            if (bVar2) {
              *piVar13 = iVar7 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
          if (iVar7 < 1) {
            operator_delete(puVar12);
          }
        }
        plVar4 = plStack_130;
        plStack_130 = plVar5;
      }
      plStack_130 = plVar4;
      if (local_138 != (long *)0x0) {
        operator_delete(local_138);
      }
      iVar6 = iVar6 + 1;
    } while (iVar6 < (int)((ulong)(lStack_a0 - local_a8) >> 3));
  }
  TextScanner::~TextScanner((TextScanner *)&local_a8);
  if (___stack_chk_guard == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
