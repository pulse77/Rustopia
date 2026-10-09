
/* WARNING: Removing unreachable block (ram,0x00a51a54) */
/* WARNING: Removing unreachable block (ram,0x00a51a14) */
/* WARNING: Removing unreachable block (ram,0x00a519d4) */
/* WARNING: Removing unreachable block (ram,0x00a51994) */
/* WARNING: Removing unreachable block (ram,0x00a51954) */
/* WARNING: Removing unreachable block (ram,0x00a51914) */
/* WARNING: Removing unreachable block (ram,0x00a518d4) */
/* WARNING: Removing unreachable block (ram,0x00a51894) */
/* WARNING: Removing unreachable block (ram,0x00a51854) */
/* WARNING: Removing unreachable block (ram,0x00a51814) */
/* WARNING: Removing unreachable block (ram,0x00a517d4) */
/* WARNING: Removing unreachable block (ram,0x00a51794) */
/* WARNING: Removing unreachable block (ram,0x00a51754) */
/* WARNING: Removing unreachable block (ram,0x00a51714) */
/* WARNING: Removing unreachable block (ram,0x00a512c0) */
/* WARNING: Removing unreachable block (ram,0x00a512a0) */
/* WARNING: Removing unreachable block (ram,0x00a516f4) */
/* WARNING: Removing unreachable block (ram,0x00a51734) */
/* WARNING: Removing unreachable block (ram,0x00a51774) */
/* WARNING: Removing unreachable block (ram,0x00a517b4) */
/* WARNING: Removing unreachable block (ram,0x00a517f4) */
/* WARNING: Removing unreachable block (ram,0x00a51834) */
/* WARNING: Removing unreachable block (ram,0x00a51874) */
/* WARNING: Removing unreachable block (ram,0x00a518b4) */
/* WARNING: Removing unreachable block (ram,0x00a518f4) */
/* WARNING: Removing unreachable block (ram,0x00a51934) */
/* WARNING: Removing unreachable block (ram,0x00a51974) */
/* WARNING: Removing unreachable block (ram,0x00a519b4) */
/* WARNING: Removing unreachable block (ram,0x00a519f4) */
/* WARNING: Removing unreachable block (ram,0x00a51a34) */
/* WARNING: Removing unreachable block (ram,0x00a51a74) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldSelectMenuCreate(Entity*, char const*) */

Entity * WorldSelectMenuCreate(Entity *param_1,char *param_2)

{
  VariantDB *this;
  long *plVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  float fVar5;
  int iVar6;
  Entity *pEVar7;
  long lVar8;
  int *piVar9;
  Entity *pEVar10;
  undefined8 uVar11;
  undefined4 *puVar12;
  MessageManager *pMVar13;
  float fVar14;
  float fVar15;
  undefined8 uVar16;
  undefined8 uVar17;
  undefined1 auStack_408 [8];
  long local_400;
  undefined1 auStack_3f8 [8];
  long local_3f0;
  undefined1 auStack_3e8 [8];
  long local_3e0;
  long local_3d8;
  long local_3d0;
  undefined1 auStack_3c8 [8];
  long local_3c0;
  undefined1 auStack_3b8 [8];
  long local_3b0;
  code *local_3a8;
  slot<boost::function<void(VariantList*)>> asStack_3a0 [8];
  long *local_398;
  ulong local_390;
  undefined1 auStack_388 [24];
  undefined1 auStack_370 [8];
  long local_368;
  undefined1 auStack_360 [8];
  long local_358;
  undefined1 auStack_350 [8];
  long local_348;
  code *local_340;
  slot<boost::function<void(VariantList*)>> asStack_338 [8];
  long *local_330;
  ulong local_328;
  undefined1 auStack_320 [24];
  undefined1 auStack_308 [8];
  long local_300;
  undefined1 auStack_2f8 [8];
  long local_2f0;
  undefined1 auStack_2e8 [8];
  long local_2e0;
  undefined1 auStack_2d8 [8];
  long local_2d0;
  undefined1 auStack_2c8 [8];
  long local_2c0;
  undefined1 auStack_2b8 [8];
  long local_2b0;
  undefined1 auStack_2a8 [8];
  long local_2a0;
  code *local_298;
  slot<boost::function<void(VariantList*)>> asStack_290 [8];
  long *local_288;
  ulong local_280;
  undefined1 auStack_278 [24];
  undefined1 auStack_260 [8];
  long local_258;
  code *local_250;
  slot<boost::function<void(VariantList*)>> asStack_248 [8];
  long *local_240;
  ulong local_238;
  undefined1 auStack_230 [24];
  undefined1 auStack_218 [8];
  long local_210;
  undefined1 auStack_208 [8];
  long local_200;
  undefined1 auStack_1f8 [8];
  long local_1f0;
  undefined1 auStack_1e8 [8];
  long local_1e0;
  long local_1d8;
  undefined1 auStack_1d0 [8];
  long local_1c8;
  undefined1 auStack_1c0 [8];
  long local_1b8;
  undefined1 auStack_1b0 [8];
  long local_1a8;
  undefined1 auStack_1a0 [8];
  long local_198;
  float local_190;
  uint local_18c [3];
  float local_180;
  float local_17c;
  undefined1 auStack_178 [8];
  undefined8 local_170;
  undefined1 auStack_168 [8];
  undefined1 auStack_160 [8];
  long local_158;
  undefined1 auStack_150 [8];
  long local_148;
  undefined1 auStack_140 [8];
  long local_138;
  undefined1 auStack_130 [8];
  long local_128 [2];
  connection acStack_118 [24];
  connection acStack_100 [24];
  connection acStack_e8 [24];
  connection acStack_d0 [24];
  undefined4 local_b8 [8];
  undefined1 *local_98;
  undefined8 uStack_90;
  long local_88;

  lVar4 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  pEVar7 = (Entity *)GetEntityRoot();
  FUN_010edbf8(local_128,"WorldSelectMenu",auStack_130);
  Entity::GetEntityByName(pEVar7,(string *)local_128);
  if ((undefined8 *)(local_128[0] + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_128[0] + -8);
    do {
      iVar6 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_128[0] + -0x18));
    }
  }
  HideLogGrabber();
  pEVar7 = (Entity *)GetEntityRoot();
  FUN_010edbf8(&local_138,"WorldSelectMenu",auStack_140);
  lVar8 = Entity::GetEntityByName(pEVar7,(string *)&local_138);
  if ((undefined8 *)(local_138 + -0x18) != &DAT_016128d0) {
    piVar9 = (int *)(local_138 + -8);
    do {
      iVar6 = *piVar9;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
      if (bVar3) {
        *piVar9 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_138 + -0x18));
    }
  }
  if (lVar8 == 0) {
    PrepareMenusForWorldSelect();
    FUN_010edbf8(&local_148,"WorldSelectMenu",auStack_150);
    FUN_010edbf8(&local_158,"interface/large/generic_menu.rttex",auStack_160);
    pEVar7 = (Entity *)CreateOverlayEntity(0,0,param_1,&local_148,&local_158);
    if ((undefined8 *)(local_158 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_158 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_158 + -0x18));
      }
    }
    if ((undefined8 *)(local_148 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_148 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_148 + -0x18));
      }
    }
    GetScreenSize();
    EntitySetScaleBySize(pEVar7,auStack_168,0,0);
    local_170 = 0;
    GetScreenSize();
    CreateOverlayRectEntity(pEVar7,&local_170,auStack_178,0x5a,0);
    iPadMap(45.0,10.0);
    iPadMap(978.0,234.0);
    iPadMapX(280.0);
    GetFontAndScaleToFitThisLinesPerScreenY((eFont *)local_18c,&local_190,20.0);
    lVar8 = GetBaseApp();
    fVar14 = (float)RTFont::GetLineHeight
                              ((RTFont *)(lVar8 + (ulong)local_18c[0] * 0x178 + 0x3f0),local_190);
    local_17c = _DAT_015f8e24 + DAT_015f8dcc;
    fVar14 = (float)iPadMapY(fVar14);
    local_17c = fVar14 + local_17c;
    FUN_010edbf8(&local_198,"name",auStack_1a0);
    fVar5 = local_17c;
    fVar14 = local_180;
    FUN_010edbf8(&local_1a8,"World Name: ",auStack_1b0);
    lVar8 = CreateTextLabelEntity(fVar14,fVar5 + 2.0,pEVar7,&local_198,&local_1a8);
    if ((undefined8 *)(local_1a8 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_1a8 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_1a8 + -0x18));
      }
    }
    if ((undefined8 *)(local_198 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_198 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_198 + -0x18));
      }
    }
    SetupTextEntity(local_190,lVar8,local_18c[0]);
    FUN_010edbf8(&local_1b8,"size2d",auStack_1c0);
    piVar9 = (int *)VariantDB::GetVar((VariantDB *)(lVar8 + 0x70),(string *)&local_1b8);
    if (*piVar9 == 0) {
      *piVar9 = 3;
      piVar9[4] = 0;
      piVar9[5] = 0;
      if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
            **)(piVar9 + 10) !=
          (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
           *)0x0) {
        boost::
        signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                       **)(piVar9 + 10),(Variant *)piVar9);
      }
    }
    fVar14 = (float)piVar9[4];
    if ((undefined8 *)(local_1b8 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_1b8 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_1b8 + -0x18));
      }
    }
    FUN_010edbf8(&local_1c8,"name_input_box",auStack_1d0);
    fVar15 = local_17c;
    fVar5 = local_180;
    lVar8 = GetApp();
    FUN_010edbf8(&local_1e0,"lastworld",auStack_1e8);
    FUN_010edbf8(&local_1f0,"START",auStack_1f8);
    local_98 = &DAT_016128e8;
    uStack_90 = 0;
    local_b8[0] = 0;
    Variant::Set((string *)local_b8);
    lVar8 = VariantDB::GetVarWithDefault
                      ((VariantDB *)(lVar8 + 0xf28),(string *)&local_1e0,(Variant *)local_b8);
    FUN_010f1568(&local_1d8,lVar8 + 0x20);
    iVar6 = GetScreenSizeX();
    pEVar10 = (Entity *)
              CreateInputTextEntity
                        (fVar14 + fVar5 + 5.0,fVar15,(float)iVar6 * 0.6,0,pEVar7,&local_1c8,
                         &local_1d8);
    if ((undefined8 *)(local_1d8 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_1d8 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_1d8 + -0x18));
      }
    }
    Variant::~Variant((Variant *)local_b8);
    if ((undefined8 *)(local_1f0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_1f0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_1f0 + -0x18));
      }
    }
    if ((undefined8 *)(local_1e0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_1e0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_1e0 + -0x18));
      }
    }
    if ((undefined8 *)(local_1c8 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_1c8 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_1c8 + -0x18));
      }
    }
    FUN_010edbf8(&local_200,"InputTextRender",auStack_208);
    lVar8 = Entity::GetComponentByName(pEVar10,(string *)&local_200,false);
    if ((undefined8 *)(local_200 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_200 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_200 + -0x18));
      }
    }
    FUN_010edbf8(&local_210,"OnInputChange",auStack_218);
    this = (VariantDB *)(lVar8 + 0x30);
    uVar11 = VariantDB::GetFunction(this,(string *)&local_210);
    local_250 = OnInputChange;
    boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
              (asStack_248,(_func_void_VariantList_ptr *)&local_250);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::connect(acStack_d0,uVar11,asStack_248,0);
    boost::signals::connection::~connection(acStack_d0);
    if (local_238 != 0) {
      if (((local_238 & 1) == 0) && (*(code **)(local_238 & 0xfffffffffffffffe) != (code *)0x0)) {
        (**(code **)(local_238 & 0xfffffffffffffffe))(auStack_230,auStack_230,2);
      }
      local_238 = 0;
    }
    if (local_240 != (long *)0x0) {
      plVar1 = local_240 + 1;
      do {
        iVar6 = (int)*plVar1 + -1;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(plVar1,0x10);
        if (bVar3) {
          *(int *)plVar1 = iVar6;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 == 0) {
        (**(code **)(*local_240 + 0x10))(local_240);
        piVar9 = (int *)((long)local_240 + 0xc);
        do {
          iVar6 = *piVar9;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar3) {
            *piVar9 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar6 + -1 == 0) {
          (**(code **)(*local_240 + 0x18))(local_240);
        }
      }
    }
    if ((undefined8 *)(local_210 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_210 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_210 + -0x18));
      }
    }
    FUN_010edbf8(&local_258,"OnUpdate",auStack_260);
    uVar11 = VariantDB::GetFunction((VariantDB *)(pEVar7 + 0x70),(string *)&local_258);
    local_298 = OnUpdate;
    boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
              (asStack_290,(_func_void_VariantList_ptr *)&local_298);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::connect(acStack_e8,uVar11,asStack_290,0);
    boost::signals::connection::~connection(acStack_e8);
    if (local_280 != 0) {
      if (((local_280 & 1) == 0) && (*(code **)(local_280 & 0xfffffffffffffffe) != (code *)0x0)) {
        (**(code **)(local_280 & 0xfffffffffffffffe))(auStack_278,auStack_278,2);
      }
      local_280 = 0;
    }
    if (local_288 != (long *)0x0) {
      plVar1 = local_288 + 1;
      do {
        iVar6 = (int)*plVar1 + -1;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(plVar1,0x10);
        if (bVar3) {
          *(int *)plVar1 = iVar6;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 == 0) {
        (**(code **)(*local_288 + 0x10))(local_288);
        piVar9 = (int *)((long)local_288 + 0xc);
        do {
          iVar6 = *piVar9;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar3) {
            *piVar9 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar6 + -1 == 0) {
          (**(code **)(*local_288 + 0x18))(local_288);
        }
      }
    }
    if ((undefined8 *)(local_258 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_258 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
                    /* try { // try from 00a51868 to 00b5198b has its CatchHandler @ 00a51868
                       catch() { ... } // from try @ 00a51868 with catch @ 00a51868
                       catch() { ... } // from try @ 00a519ac with catch @ 00a51868
                       catch() { ... } // from try @ 00a51a2c with catch @ 00a51868
                       catch() { ... } // from try @ 00a51a48 with catch @ 00a51868 */
        operator_delete((undefined8 *)(local_258 + -0x18));
      }
    }
    FUN_010edbf8(&local_2a0,"truncateTextIfNeeded",auStack_2a8);
    puVar12 = (undefined4 *)VariantDB::GetVar(this,(string *)&local_2a0);
    *puVar12 = 5;
    puVar12[4] = 1;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar12 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar12 + 10),(Variant *)puVar12);
    }
    if ((undefined8 *)(local_2a0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_2a0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_2a0 + -0x18));
      }
    }
    FUN_010edbf8(&local_2b0,"borderColor",auStack_2b8);
    puVar12 = (undefined4 *)VariantDB::GetVar(this,(string *)&local_2b0);
    *puVar12 = 5;
    puVar12[4] = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar12 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar12 + 10),(Variant *)puVar12);
    }
    if ((undefined8 *)(local_2b0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_2b0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_2b0 + -0x18));
      }
    }
    FUN_010edbf8(&local_2c0,"filtering",auStack_2c8);
    puVar12 = (undefined4 *)VariantDB::GetVar(this,(string *)&local_2c0);
    *puVar12 = 5;
    puVar12[4] = 1;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar12 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar12 + 10),(Variant *)puVar12);
    }
    if ((undefined8 *)(local_2c0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_2c0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_2c0 + -0x18));
      }
    }
    FUN_010edbf8(&local_2d0,"inputLengthMax",auStack_2d8);
    puVar12 = (undefined4 *)VariantDB::GetVar(this,(string *)&local_2d0);
    *puVar12 = 5;
    puVar12[4] = 0x20;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar12 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar12 + 10),(Variant *)puVar12);
    }
    if ((undefined8 *)(local_2d0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_2d0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_2d0 + -0x18));
      }
    }
    SetupTextEntity(local_190,pEVar10,local_18c[0]);
    AddBMPRectAroundEntity(0x41200000,local_190,pEVar10,0xccb887ff,0xccb887ff,1,local_18c[0]);
    iPadMapX(512.0);
    local_18c[0] = 1;
    local_190 = 1.0;
    uVar11 = iPadMapY(20.0);
    GetFontAndScaleToFitThisLinesPerScreenY((eFont *)local_18c,&local_190,9.0);
    FUN_010edbf8(&local_2e0,"Start",auStack_2e8);
    uVar16 = iPadMapX(600.0);
    uVar17 = iPadMapY(630.0);
    FUN_010edbf8(&local_2f0,"Enter World",auStack_2f8);
    pEVar10 = (Entity *)CreateTextButtonEntity(uVar16,uVar17,pEVar7,&local_2e0,&local_2f0,0);
    if ((undefined8 *)(local_2f0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_2f0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_2f0 + -0x18));
      }
    }
    if ((undefined8 *)(local_2e0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_2e0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_2e0 + -0x18));
      }
    }
    FUN_010edbf8(&local_300,"OnButtonSelected",auStack_308);
    uVar16 = VariantDB::GetFunction((VariantDB *)(pEVar10 + 0x70),(string *)&local_300);
    local_340 = WorldSelectMenuOnSelect;
    boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
              (asStack_338,(_func_void_VariantList_ptr *)&local_340);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::connect(acStack_100,uVar16,asStack_338,0);
    boost::signals::connection::~connection(acStack_100);
    if (local_328 != 0) {
      if (((local_328 & 1) == 0) && (*(code **)(local_328 & 0xfffffffffffffffe) != (code *)0x0)) {
        (**(code **)(local_328 & 0xfffffffffffffffe))(auStack_320,auStack_320,2);
      }
      local_328 = 0;
    }
    if (local_330 != (long *)0x0) {
      plVar1 = local_330 + 1;
      do {
        iVar6 = (int)*plVar1 + -1;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(plVar1,0x10);
        if (bVar3) {
          *(int *)plVar1 = iVar6;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 == 0) {
        (**(code **)(*local_330 + 0x10))(local_330);
        piVar9 = (int *)((long)local_330 + 0xc);
        do {
          iVar6 = *piVar9;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar3) {
            *piVar9 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar6 + -1 == 0) {
          (**(code **)(*local_330 + 0x18))(local_330);
        }
      }
    }
    if ((undefined8 *)(local_300 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_300 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_300 + -0x18));
      }
    }
    SetupTextEntity(local_190,pEVar10,local_18c[0]);
    pStartBtnEntityBG =
         AddBMPRectAroundEntity(uVar11,local_190,pEVar10,0xccb887ff,0xccb887ff,1,local_18c[0]);
    SetTextShadowColor(pEVar10,0x96);
    AddHotKeyToButton(pEVar10,0xd);
    SetButtonRepeatDelayMS(pEVar10,1000);
    pStartBtnEntity = pEVar10;
    FUN_010edbf8(&local_348,"Back",auStack_350);
    uVar16 = iPadMapX(100.0);
    uVar17 = iPadMapY(630.0);
    FUN_010edbf8(&local_358,"Back",auStack_360);
    pEVar10 = (Entity *)CreateTextButtonEntity(uVar16,uVar17,pEVar7,&local_348,&local_358,0);
    if ((undefined8 *)(local_358 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_358 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_358 + -0x18));
      }
    }
    if ((undefined8 *)(local_348 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_348 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
                    /* try { // try from 00a5198c to 00b51997 has its CatchHandler @ 00a519f8 */
        operator_delete((undefined8 *)(local_348 + -0x18));
      }
    }
    FUN_010edbf8(&local_368,"OnButtonSelected",auStack_370);
    uVar16 = VariantDB::GetFunction((VariantDB *)(pEVar10 + 0x70),(string *)&local_368);
    local_3a8 = WorldSelectMenuOnSelect;
    boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
              (asStack_3a0,(_func_void_VariantList_ptr *)&local_3a8);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::connect(acStack_118,uVar16,asStack_3a0,0);
    boost::signals::connection::~connection(acStack_118);
    if (local_390 != 0) {
      if (((local_390 & 1) == 0) && (*(code **)(local_390 & 0xfffffffffffffffe) != (code *)0x0)) {
        (**(code **)(local_390 & 0xfffffffffffffffe))(auStack_388,auStack_388,2);
      }
      local_390 = 0;
    }
    if (local_398 != (long *)0x0) {
      plVar1 = local_398 + 1;
      do {
        iVar6 = (int)*plVar1 + -1;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(plVar1,0x10);
        if (bVar3) {
          *(int *)plVar1 = iVar6;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 == 0) {
        (**(code **)(*local_398 + 0x10))(local_398);
        piVar9 = (int *)((long)local_398 + 0xc);
        do {
          iVar6 = *piVar9;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar3) {
            *piVar9 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar6 + -1 == 0) {
          (**(code **)(*local_398 + 0x18))(local_398);
        }
      }
    }
    if ((undefined8 *)(local_368 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_368 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
                    /* try { // try from 00a519a4 to 00b519ab has its CatchHandler @ 00a519f4 */
      if (iVar6 < 1) {
                    /* try { // try from 00a519ac to 00b51a07 has its CatchHandler @ 00a51868 */
        operator_delete((undefined8 *)(local_368 + -0x18));
      }
    }
    SetupTextEntity(local_190,pEVar10,local_18c[0]);
    AddBMPRectAroundEntity(uVar11,local_190,pEVar10,0xccb887ff,0xccb887ff,1,local_18c[0]);
    SetTextShadowColor(pEVar10,0x96);
    AddHotKeyToButton(pEVar10,500000);
    GetFontAndScaleToFitThisLinesPerScreenY((eFont *)local_18c,&local_190,25.0);
    FUN_010edbf8(&local_3b0,"txtStatus",auStack_3b8);
    fVar5 = local_17c;
    fVar15 = (float)iPadMapY(40.0);
    FUN_010edbf8(&local_3c0,"Enter a unique name to create world",auStack_3c8);
    pTextEntity = CreateTextLabelEntity
                            (fVar14 + local_180 + 5.0,fVar5 - fVar15,pEVar7,&local_3b0,&local_3c0);
    if ((undefined8 *)(local_3c0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_3c0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_3c0 + -0x18));
      }
    }
    if ((undefined8 *)(local_3b0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_3b0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_3b0 + -0x18));
      }
    }
    SetupTextEntity(local_190,pTextEntity,local_18c[0]);
    ApplyWorldSelectData(param_2);
    SlideScreen(pEVar7,true,500,0);
    pMVar13 = (MessageManager *)GetMessageManager();
    lVar8 = GetApp();
    FUN_010f1568(&local_3d0,lVar8 + 0x1120);
    MessageManager::SendGame(pMVar13,0x31,&local_3d0,200,1);
    if ((undefined8 *)(local_3d0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_3d0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
                    /* try { // try from 00a51a08 to 00b51a0f has its CatchHandler @ 00a51a3c */
        operator_delete((undefined8 *)(local_3d0 + -0x18));
      }
    }
    isCallInProgress = 0;
    pEVar10 = (Entity *)GetEntityRoot();
    FUN_010edbf8(&local_3e0,"name_input_box",auStack_3e8);
    pEVar10 = (Entity *)Entity::GetEntityByName(pEVar10,(string *)&local_3e0);
    FUN_010edbf8(&local_3f0,"InputTextRender",auStack_3f8);
    lVar8 = Entity::GetComponentByName(pEVar10,(string *)&local_3f0,false);
    FUN_010edbf8(&local_400,"text",auStack_408);
    lVar8 = VariantDB::GetVar((VariantDB *)(lVar8 + 0x30),(string *)&local_400);
    FUN_010f1568(&local_3d8,lVar8 + 0x20);
    ChangeStatus(&local_3d8,0,0);
    if ((undefined8 *)(local_3d8 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_3d8 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
                    /* try { // try from 00a51a28 to 00b51a2b has its CatchHandler @ 00a51a40 */
                    /* try { // try from 00a51a2c to 00b51a43 has its CatchHandler @ 00a51868 */
        operator_delete((undefined8 *)(local_3d8 + -0x18));
      }
    }
    if ((undefined8 *)(local_400 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_400 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00a51a28 with catch @ 00a51a40 */
                    /* try { // try from 00a51a44 to 00b51a47 has its CatchHandler @ 00a51a50 */
      if (iVar6 < 1) {
                    /* try { // try from 00a51a48 to 00b51a53 has its CatchHandler @ 00a51868 */
        operator_delete((undefined8 *)(local_400 + -0x18));
                    /* catch() { ... } // from try @ 00a51a44 with catch @ 00a51a50 */
      }
    }
    if ((undefined8 *)(local_3f0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_3f0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_3f0 + -0x18));
      }
    }
    if ((undefined8 *)(local_3e0 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_3e0 + -8);
      do {
        iVar6 = *piVar9;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar3) {
          *piVar9 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_3e0 + -0x18));
      }
    }
  }
  else {
    ApplyWorldSelectData(param_2);
    pEVar7 = (Entity *)0x0;
  }
  if (lVar4 != local_88) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return pEVar7;
}
