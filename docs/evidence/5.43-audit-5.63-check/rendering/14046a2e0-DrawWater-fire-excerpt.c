/* 5.63 Windows runtime dump, program Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin,
   image base 0x140000000. Ghidra MCP decompile of 14046a2e0 (Android-match name
   WorldRenderer::DrawWater), captured 2026-12-19. Excerpt: the water/fire loop.
   Tile layout: +0x52 flags, +0x54 x (byte), +0x55 y (byte), +0x56 map index.
   Renderer: +0x38 water surface, +0x40 fire surface ("game/fire.rttex"),
   +0x48 / +0x50 alternative water surfaces (items 0x15e2 / 0x1232 with tile flag 0x40).
   vtable +0x68 = SurfaceAnim::BlitScaledAnim(x, y, frameX, frameY, scale*, eAlignment,
   rgba, rotation, rotCenter*, flipX, flipY, batcher*, int, int[5.63 extra]).
   FUN_140d0fa30 = SinPulseByMS, FUN_14044f930 = GetCamera, FUN_140450490 = WorldToScreen,
   FUN_1406bc9f0 = WorldTileMap::ChooseVisual_Flag (8-neighbour smart edge). */

            lVar15 = *plVar17;
            if ((*(ushort *)(lVar15 + 0x52) >> 10 & 1) == 0) {          /* no water (0x400) */
              if ((*(ushort *)(lVar15 + 0x52) >> 0xc & 1) != 0) {        /* fire (0x1000)    */
                fVar21 = (float)FUN_140d0fa30(0x32a);
                bVar3 = *(byte *)(lVar15 + 0x55);
                fVar22 = (float)FUN_140d0fa30(((uint)*(ushort *)(lVar15 + 0x56) +
                                              (*(ushort *)(lVar15 + 0x56) / 0x29) * -0x29) * -0x19 +
                                              0x54b);
                bVar4 = *(byte *)(lVar15 + 0x54);
                fVar23 = (float)FUN_140d0fa30(700);
                uVar5 = *(ushort *)(lVar15 + 0x56);
                iVar10 = (int)((ulonglong)uVar5 * 0xbacf914d >> 0x20);
                fVar24 = (float)FUN_140d0fa30(((uint)uVar5 +
                                              (((uint)uVar5 - iVar10 >> 1) + iVar10 >> 5) * -0x25) *
                                              0x17 + 400);
                uVar13 = FUN_14044f930();
                fStack_138 = fVar24 + fVar23 + fVar23 + (float)bVar4 * 32.0 + 16.0;
                fStack_134 = fVar22 + (((float)bVar3 * 32.0 + fVar21 * 3.0) - 5.0) + 16.0;
                puVar14 = (undefined4 *)FUN_140450490(uVar13,auStack_f0,&fStack_138);
                uVar1 = *puVar14;
                uVar2 = puVar14[1];
                iVar10 = FUN_1406bc9f0(*(longlong *)(param_1 + 8) + 0x88,
                                       *(undefined1 *)(lVar15 + 0x54),*(undefined1 *)(lVar15 + 0x55)
                                       ,0x1000);
                lVar15 = FUN_14044f930();
                uStack_130 = 0;
                fStack_128 = *(float *)(lVar15 + 0x28) * 1.1;
                uVar11 = iVar10 >> 0x1f & 7;
                uVar12 = iVar10 + uVar11;
                fStack_124 = *(float *)(lVar15 + 0x2c) * 1.1;
                (**(code **)(**(longlong **)(param_1 + 0x40) + 0x68))
                          (*(longlong **)(param_1 + 0x40),uVar1,uVar2,(uVar12 & 7) - uVar11,
                           (int)uVar12 >> 3,&fStack_128,1,0xffffffb4,0,&uStack_130,0,0,
                           &DAT_141b14140,0,2);
              }
            }
            else {
              /* water: frame = FUN_1406bc9f0(...,0x400); surface +0x38 (or +0x48 for item
                 0x15e2 / +0x50 for item 0x1232 when tile flag 0x40); scale = camera scale;
                 alignment 0 (upper-left); rgba 0xffffffaa; batcher DAT_141c18920 */
              (*pcVar19)(plVar18,uVar1,uVar2,iVar10,iVar20,puVar14,0,0xffffffaa,0,puVar25,0,0,
                         &DAT_141c18920,0,2);
            }
        ...
        RenderBatcher::Flush(&DAT_141c18920,0xffffffffffffffff);
        RenderBatcher::Flush(&DAT_141b14140,0xffffffffffffffff);   /* fire batcher flushed last */

/* Fire surface load, WorldRenderer ctor (5.63), Ghidra get_assembly_context:
   1415f1d48 = "game/fire.rttex" (read_memory: 67616d652f666972652e727474657800)
140452a20: MOVSD XMM0,qword ptr [0x1415f1d48]          ; copy "game/fire.rttex"
140452a5e: CALL 0x1403959f0                            ; App::GetSmartFileName
140452a6d: CALL 0x140ce11a0                            ; ResourceManager::GetSurfaceAnim
140452a72: MOV qword ptr [RSI + 0x40],RAX              ; m_fireImg
140452a89: CMP dword ptr [RCX + 0x68],0x1              ; framesX == 1 ?
140452a91: CALL 0x140ccda00                            ; SetSmoothing(false)
140452a9d: MOV EDX,0x20 ; MOV R8D,EDX ; CALL [RAX+0x58] ; SetupAnim(32,32)
140452aac: MOV dword ptr [RAX + 0x34],0x1              ; m_blendingMode = 1 (BLENDING_ADDITIVE in 5.43 types)
140452ab5: LEA RCX,[0x1415f1d28] ; CALL 0x140c39b70    ; LogMsg (else branch, surface missing)
*/
