# Accepted Q-12 artifacts

The run-r1 audit checked all three Gmsh and GetDP command logs through their
completion lines. The commands name the pinned tool paths and versions, the
nominal free-fan deck, and refinement factors 1, 0.5 and 0.25. GetDP ran Laplace
before Unipolar, with Laplace initialization and the staged deck's default 600
steps. The staged case deck matches `2d8b91c` with the include path rewritten.
The two linked includes match the same revision. All three meshes were
reproduced byte for byte using that revision's geometry and the pinned Gmsh.
The historical geometry SHA-256 is
`0e3347f321cae5f0fec0dfd787df74f5979996e475faec867e30e05fd39b6021`.
The logs establish the historical tool paths and reported versions. They do
not attest the historical GetDP binary bytes.

The campaign fingerprints below are ordered as geometry, case deck, Unipolar
include, force include, Gmsh and GetDP. The campaign staged decks match
`1cf30d8` with the runner's include rewrites. The campaign meshes listed here
were reproduced byte for byte with the frozen geometry and pinned Gmsh.
The baseline completion marker predates fingerprinting and is accepted by
its exact artifact hashes and audited commands. At audit time `mu_lo` was
complete and `mu_hi` and both first secant trials were still running. Only
their stable mesh and Laplace inputs are listed. Completed round-one runs
also require the original marker's campaign fingerprint and matching complete
command logs. Future outputs from that binary are verified on resume using
that evidence and any already listed hashes.

| Campaign or repository-relative artifact | SHA-256 (colon-separated for campaign fingerprints) |
| --- | --- |
| `vmb13` | `95e52c7c4eeb5e376856014c1fb727e7af781c48efb88333a659255b827e6e2d:8ebfea9031fd8888de842a3e49fa16ba0784492f7654c0767cb0a15a46416836:ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382:ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea:9dccade5dd1374b28c18af9085d7ce63216cf7ac39d3cefbc0adbfabafba2c7f:a357510b6dc45786a96deddac4f93b7c147f95cf2a6809d6a01dd5c154c42fcd` |
| `uq` | `57dddb0f4e952b927dd6fb088a46c3cc313a5e4e11a04396abd7d568b2f56525:46f144dc5981d3d6ea2a739d78b7f2d206b56d841125161aa97eaeac6194ebe3:ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382:ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea:9dccade5dd1374b28c18af9085d7ce63216cf7ac39d3cefbc0adbfabafba2c7f:a357510b6dc45786a96deddac4f93b7c147f95cf2a6809d6a01dd5c154c42fcd` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/case.msh` | `5b956b396c235debd59f963bfc0a281e1636b991006b1a52b2ca59c39f929efb` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/case.pro` | `d7d9276b952792775f0d1488790642e01acb602eb315ba2bf3fdbd08eed0ef33` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/v_init.pos` | `f48604034da258c13eef12bf10eef1e948f477e1346508f11dc73c6f717816f4` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/gmsh.log` | `f36ba11e2a03b897c1ba44b8fcc75cec785a17424ead6df4704cd71cedcb844a` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/laplace.log` | `94910ef2c750f830345efed897bc9bc1bf6d3c321d215d20c78b9b86cef23ece` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/getdp.log` | `90ab8b2ffa46b5b3f3e4751523847815a45379e3ce83fb5b039aa622e4056a28` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/F_vol.dat` | `f80fb98ef1c5036ccb11b37306602ab4c2cca104a63a1c02c89b28e49217d1a8` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/I_vol.dat` | `8cd00407af674ff7b5dcb6cf79deda967da203bdcc9efcb7dcf582953f5ad5d9` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/monitor_I.dat` | `4f62ece4cfcfa5ac46b0b6016f0b86e653560e765654c5b583335de48b3ba4f8` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/monitor_Q.dat` | `e83703aa940df8a3712dcd0e1af98d7405f8aecb352f1c216f463d45b12f2b39` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p25/run_complete` | `0180b66e669840075d9782ee981fcc7b61e7c3c09136d10bd8f54feb536227e2` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/case.msh` | `90f669af38f594fc0130d018aba38c40ce405078cd01bc92eee53d73edb30c75` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/case.pro` | `d7d9276b952792775f0d1488790642e01acb602eb315ba2bf3fdbd08eed0ef33` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/v_init.pos` | `ba6c8aff40edfd075aa744f4773c9a6ec746ee6995bb4f75272b882974f6fe2a` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/gmsh.log` | `be48f5ecdcce8d627ead7de076c01ecd0a454a4ee133fa17e246a698ce2d5606` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/laplace.log` | `fc62e8cd9aec9903383587c133e29c198677cdad2976b320fba459af49852ee8` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/getdp.log` | `f68a716a540aae4139913e37a32da354bfc672cb7a9941100dc465692b9f3d03` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/F_vol.dat` | `6de50742ecafda186a512dadd2f89d2bb6eb8b97c7fc13e73744c9fab27de5e7` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/I_vol.dat` | `cca2502c50be42626ca7dffdf2518970d073766f537b7b4d77ce1893930462c1` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/monitor_I.dat` | `d0736f16f2586cc7804a9c4d341003b8bb3e6fc3e90ac06f2c12a2b46b03d38b` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/monitor_Q.dat` | `da0d1ee3b16edc9c02eaace268358a1d2d0a34c811a108340595531f9e74a350` |
| `engines/getdp-e01/q12/results/run-r1/ff_f0p5/run_complete` | `a4eb0872c0c85c5fb18c5c13a815012ebdbe4d9dbc9a59ade021eaad2725df16` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/case.msh` | `e943fe4a92655ff72bd485171486f329059a0c3270c98a1916dc9d62af987a82` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/case.pro` | `d7d9276b952792775f0d1488790642e01acb602eb315ba2bf3fdbd08eed0ef33` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/v_init.pos` | `df70f4c87ba170734e3fa40facc43d6a062da4d9f7121a7709c33df385d29d7c` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/gmsh.log` | `235117950b5c26dea10f5fdd115290001ae718f57e14051d3b944056f49c894f` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/laplace.log` | `aea1cbb2b8dbbd0b90066aab40ebd555f23aae688a0845d63870a3ee6ed55c63` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/getdp.log` | `12946abf215b9f6870530f10fabae66648a460da6df0e109c162af1210d1124c` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/F_vol.dat` | `284ccd9d1115b0ef0f9c6bc0e3edc23486466066e16659b1d4d7ed8626de4dca` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/I_vol.dat` | `07a71c2f2fff9a5c3d6ef20fb4747d5528ff4157068d1cd32bc8535f076573e6` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/monitor_I.dat` | `b0c078161716e04a8c534490e42f8cf364607d30f0867c143bf2810e586226f4` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/monitor_Q.dat` | `9520b63c1ee83c3591977f677cf459413813fc829f24961ef5330b50e8f16e0d` |
| `engines/getdp-e01/q12/results/run-r1/ff_f1/run_complete` | `1760ab2e03a46c09a9b2a13cb1e3c192339767ee7d707370ba61293fd222c3f2` |
| `validation/runs/uq/baseline/case.msh` | `e943fe4a92655ff72bd485171486f329059a0c3270c98a1916dc9d62af987a82` |
| `validation/runs/uq/baseline/case.pro` | `46f144dc5981d3d6ea2a739d78b7f2d206b56d841125161aa97eaeac6194ebe3` |
| `validation/runs/uq/baseline/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `validation/runs/uq/baseline/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `validation/runs/uq/baseline/v_init.pos` | `df70f4c87ba170734e3fa40facc43d6a062da4d9f7121a7709c33df385d29d7c` |
| `validation/runs/uq/baseline/gmsh.log` | `21c95c590ba9e9b1736833a5ec7283c1540120b208cfec6223345112b0e79825` |
| `validation/runs/uq/baseline/laplace.log` | `5f6d9dd7bbf3d65b7cbd9ceddb3b27db4cec0bf94ce83fc0416970839d59d2a1` |
| `validation/runs/uq/baseline/getdp.log` | `01b9a8999fea97112967d07bef39367ee3dc50db3b0331ec38a0b8ad6ae6950b` |
| `validation/runs/uq/baseline/F_vol.dat` | `bc5484733a8bd87b04eb05d52598fd845aea832e59e6c997afd2a3e884502e99` |
| `validation/runs/uq/baseline/I_vol.dat` | `57e1a5a5f9b362630301d06a6ca41cab449d44883284bf0286e8796082c40113` |
| `validation/runs/uq/baseline/monitor_I.dat` | `3ac0e99c886303d0909011d311f821c31f03942be924b7402e5ab9be84f7194b` |
| `validation/runs/uq/baseline/monitor_Q.dat` | `4f809b3bb79468dc6359a6ab96904e6bd1d46a3288101756e57590856582791e` |
| `validation/runs/uq/baseline/run_complete` | `45aa5399585226565e12017a53d72884848a469b7486c171bf53d78e734afcd0` |
| `validation/runs/uq/mu_lo/case.msh` | `e943fe4a92655ff72bd485171486f329059a0c3270c98a1916dc9d62af987a82` |
| `validation/runs/uq/mu_lo/case.pro` | `46f144dc5981d3d6ea2a739d78b7f2d206b56d841125161aa97eaeac6194ebe3` |
| `validation/runs/uq/mu_lo/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `validation/runs/uq/mu_lo/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `validation/runs/uq/mu_lo/v_init.pos` | `df70f4c87ba170734e3fa40facc43d6a062da4d9f7121a7709c33df385d29d7c` |
| `validation/runs/uq/mu_lo/gmsh.log` | `4c76ef492cf03b43efaf23d562478309d5d97c553aead5a109d5310186f87856` |
| `validation/runs/uq/mu_lo/laplace.log` | `f23867516ca0da1d1296a9dace5638bc9d15e5ed81355cb718a5aa1c35f3df7c` |
| `validation/runs/uq/mu_lo/getdp.log` | `4422b2b88e83d6c62bec15f9aa26bd16bef0a26338099c37f8ab4155e28795ab` |
| `validation/runs/uq/mu_lo/F_vol.dat` | `a15beac27dbaacbc3583d0689efc6a67951bfcc1a841f99f97f2183b3b45193d` |
| `validation/runs/uq/mu_lo/I_vol.dat` | `28ff0339594f026e72b0785d0728c68a77fe1ba4ed15398783ee6636b55dffc0` |
| `validation/runs/uq/mu_lo/monitor_I.dat` | `eb71004fcc76a681330ce87cf73ad0170cf0a79f7f8e47319c064382ef95dd7f` |
| `validation/runs/uq/mu_lo/monitor_Q.dat` | `7853eeca8dc15b25c65e9496dd2d56bca624eacee8a1c6cdce6960565bc84787` |
| `validation/runs/uq/mu_lo/run_complete` | `6cabb7561bd79dfeaf3072495be55adaae7423dcd987bb2601353e4cdcf826bf` |
| `validation/runs/uq/mu_hi/case.msh` | `e943fe4a92655ff72bd485171486f329059a0c3270c98a1916dc9d62af987a82` |
| `validation/runs/uq/mu_hi/case.pro` | `46f144dc5981d3d6ea2a739d78b7f2d206b56d841125161aa97eaeac6194ebe3` |
| `validation/runs/uq/mu_hi/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `validation/runs/uq/mu_hi/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `validation/runs/uq/mu_hi/v_init.pos` | `df70f4c87ba170734e3fa40facc43d6a062da4d9f7121a7709c33df385d29d7c` |
| `validation/runs/uq/mu_hi/gmsh.log` | `cc2f65369e1eade7100da6dfc5a595150ba83c2724196214092cb316615807f9` |
| `validation/runs/uq/mu_hi/laplace.log` | `cba493d65285ccc281f6132324d22c3ff4c08b26ce9d5d2e37cbec53e1451771` |
| `validation/runs/vmb13/d9/secant/1/case.msh` | `37f74418cfa63e33c07a8ae725072b48676363cade60bbb77a86dd75f7a2cbc6` |
| `validation/runs/vmb13/d9/secant/1/case.pro` | `8ebfea9031fd8888de842a3e49fa16ba0784492f7654c0767cb0a15a46416836` |
| `validation/runs/vmb13/d9/secant/1/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `validation/runs/vmb13/d9/secant/1/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `validation/runs/vmb13/d9/secant/1/v_init.pos` | `dcc1e24fea944ba225e0523a17300084637e53a3578169414cb86da0fab6957f` |
| `validation/runs/vmb13/d9/secant/1/gmsh.log` | `95852bef4f543a06457dc0ec39eaf6a07fd9705f684866e8455036ccbd51749a` |
| `validation/runs/vmb13/d9/secant/1/laplace.log` | `bd3458f587135c19666396320da0d0c5fb0807ce8a39e2f4abfd2966ae46e789` |
| `validation/runs/vmb13/d15/secant/1/case.msh` | `82db5adf4bc55e5502180f5f284311e71d58d686930d9575dd87c74514ee4bdb` |
| `validation/runs/vmb13/d15/secant/1/case.pro` | `8ebfea9031fd8888de842a3e49fa16ba0784492f7654c0767cb0a15a46416836` |
| `validation/runs/vmb13/d15/secant/1/unipolar.pro` | `ab2c4edcb9895c3cbf8a21b6e641511145f44b5577ab05024fdcc1695d036382` |
| `validation/runs/vmb13/d15/secant/1/force.pro` | `ab88a65255c2415b770e8358042046e73313e47e76517b1a4d6ea9c9b93cd7ea` |
| `validation/runs/vmb13/d15/secant/1/v_init.pos` | `403ebb70e4ca55f7daacfc995dba3e23248612d83dd8aa6fccc15f83027f270c` |
| `validation/runs/vmb13/d15/secant/1/gmsh.log` | `fa7d34f657e44233e1b6fbf2e89db8eaeec6529cbcdba695a75ea039b853032f` |
| `validation/runs/vmb13/d15/secant/1/laplace.log` | `131b3f0db5dd422b15e09fc22df9be1cfe07d34d53019131b58eb53dbd47159c` |
